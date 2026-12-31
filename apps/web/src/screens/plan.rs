//! Plan — the URL-tabbed workspace: WBS, baselines, boards, baseline vs forecast, cadence and
//! the change gate.
//!
//! The change control is the owning slice's `changes.request` and the change decision is
//! `approvals.decide`; a decision without a rationale is refused by the server with
//! `422 change_rationale_required`, and the screen shows that refusal verbatim rather than
//! deciding client-side. The cadence tab reads the programme's cadence rows and, for a PI,
//! opens or decides its plan gate through `cadences.approve_plan`.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_navigate, use_query_map};
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, fmt_int};
use crate::screens::v2_data::{get_all_pages, int, read_all_rows, text};
use crate::screens::work_package::WorkPackagePanel;
use crate::state::AppCtx;

/// The six plan tabs: `tab=` is the URL facet and an unknown value opens `wbs`.
const PLAN_TABS: [(&str, &str); 7] = [
    ("wbs", "WBS"),
    ("baselines", "Baselines"),
    ("boards", "Boards"),
    ("forecast", "Baseline vs forecast"),
    ("cadence", "Cadence"),
    ("changes", "Change control"),
    ("contribute", "Contribute"),
];

fn plan_tab(value: &str) -> String {
    if PLAN_TABS.iter().any(|(key, _)| *key == value) {
        value.to_owned()
    } else {
        "wbs".to_owned()
    }
}

/// Invoke one action and keep the server's machine code beside its sentence, so a 422 shows
/// `change_rationale_required` exactly as the server returned it.
async fn invoke_verbatim(
    ctx: AppCtx,
    name: &str,
    input: Value,
) -> Result<crate::api::Invocation, String> {
    let client = ctx.client();
    match client
        .invoke_problem(name, input, InvokeOptions::default())
        .await
    {
        Ok(invocation) => Ok(invocation),
        Err((error, problem)) => {
            let base = error.to_string();
            let text = match problem.kind.as_deref() {
                Some(kind) if !kind.is_empty() && !base.contains(kind) => {
                    format!("{base} [{kind}]")
                }
                _ => base,
            };
            Err(text)
        }
    }
}

#[derive(Clone, Debug, Default)]
struct PlanData {
    projects: Vec<Value>,
}

async fn load(ctx: AppCtx) -> Result<PlanData, ApiError> {
    let client = ctx.client();
    let projects = get_all_pages(&client, "/api/projects?limit=200").await?;
    Ok(PlanData { projects })
}

#[derive(Clone, Debug, Default)]
struct PlanDetail {
    wbs: Vec<Value>,
    baselines: Vec<Value>,
    registers: Vec<Value>,
    approvals: Vec<Value>,
}

async fn load_detail(ctx: AppCtx, project_id: String) -> Result<PlanDetail, ApiError> {
    let client = ctx.client();
    let mut detail = PlanDetail::default();
    if project_id.is_empty() {
        return Ok(detail);
    }
    if ctx.has_action("wbs.list") {
        detail.wbs =
            read_all_rows(&client, "wbs.list", json!({ "project_id": project_id })).await?;
    }
    if ctx.has_action("baselines.list") {
        detail.baselines = read_all_rows(
            &client,
            "baselines.list",
            json!({ "project_id": project_id }),
        )
        .await?;
    }
    if ctx.has_action("registers.list") {
        detail.registers = read_all_rows(
            &client,
            "registers.list",
            json!({ "project_id": project_id }),
        )
        .await?;
    }
    if ctx.has_action("approvals.list") {
        detail.approvals = read_all_rows(
            &client,
            "approvals.list",
            json!({ "project_id": project_id, "limit": 200 }),
        )
        .await?;
    }
    Ok(detail)
}

#[component]
pub fn PlanScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let navigate = use_navigate();
    let initial = query.get_untracked();
    let tab = RwSignal::new(plan_tab(&initial.get("tab").unwrap_or_default()));
    // The URL is the state in both directions: an external change (reload, Back, deep link)
    // sets the signal, and a tab click is mirrored back into the documented query facet.
    Effect::new(move |_| {
        let query = query.get();
        let requested = plan_tab(&query.get("tab").unwrap_or_default());
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
    });
    Effect::new(move |_| {
        let value = tab.get();
        let current = query.get_untracked();
        let current_tab = plan_tab(&current.get("tab").unwrap_or_default());
        if current_tab == value {
            return;
        }
        navigate(&format!("/plan?tab={value}"), NavigateOptions::default());
    });
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let selected = RwSignal::new(Option::<String>::None);
    // The work_package node whose §5.8 spec is open below the WBS; a different project cannot
    // keep the previous project's card open.
    let spec_card = RwSignal::new(Option::<String>::None);
    // A plan `work_package` node is a work package by its kind; the panel still decides from
    // the read whether a spec exists.
    let package_applicable = Signal::derive(|| true);
    Effect::new(move |_| {
        selected.get();
        spec_card.set(None);
    });
    let detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let project = selected.get();
        async move {
            match project {
                None => Ok(PlanDetail::default()),
                Some(project) => load_detail(ctx, project).await,
            }
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let detail_retry = Callback::new(move |_| detail.refetch());

    view! {
        <section class="screen" aria-labelledby="plan-title">
            <header class="screen-head">
                <div>
                    <h1 id="plan-title">"Plan"</h1>
                    <p class="muted">"The work breakdown, the baselines, the boards, the cadence and the change gate, from the tenant's rows."</p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <PlanTabs tab=tab/>
            {move || if tab.get() == "contribute" {
                view! { <crate::screens::pack::ContributeTab/> }.into_any()
            } else {
                view! {
                    {move || match data.get() {
                        None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                        Some(Ok(data)) => view! { <PlanBody data=data selected=selected/> }.into_any(),
                    }}
                    {move || if tab.get() == "cadence" {
                        view! { <PlanCadenceTab/> }.into_any()
                    } else {
                        match detail.get() {
                            None => view! { <p class="muted">"Choose a project to load its plan."</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=detail_retry/> }.into_any(),
                            Some(Ok(detail)) => view! {
                                <PlanDetailBody
                                    detail=detail
                                    project_id=selected.get().unwrap_or_default()
                                    refresh=detail_retry
                                    spec_card=spec_card
                                    tab=tab
                                />
                            }.into_any(),
                        }
                    }}
                    {move || spec_card.get().map(|card_id| view! {
                        <WorkPackagePanel
                            card_id=card_id
                            applicable=package_applicable
                            initial=None
                        />
                    })}
                }.into_any()
            }}
        </section>
    }
}

#[component]
fn PlanTabs(tab: RwSignal<String>) -> impl IntoView {
    view! {
        <nav class="tabs" role="tablist" aria-label="Plan tabs">
            {PLAN_TABS
                .into_iter()
                .map(|(key, label)| {
                    let active = move || tab.get() == key;
                    view! {
                        <button
                            type="button"
                            class="tab"
                            role="tab"
                            aria-selected=move || (tab.get() == key).to_string()
                            class:selected=active
                            data-testid=format!("plan-tab-{key}")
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
    }
}

#[component]
fn PlanBody(data: PlanData, selected: RwSignal<Option<String>>) -> impl IntoView {
    let projects = data.projects;
    view! {
        <div class="grid-3">
            <Tile label="Projects".to_owned() value=fmt_int(projects.len() as i64) detail="tenant rows".to_owned()/>
        </div>
        <h2 id="projects">"Projects"</h2>
        {if projects.is_empty() {
            view! { <Empty message="No project in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="plan-projects">
                    <thead><tr><th>"Key"</th><th>"Project"</th><th>"Status"</th><th></th></tr></thead>
                    <tbody>
                        {projects.into_iter().map(|row| {
                            let id = text(&row, "id");
                            let open = id.clone();
                            view! {
                                <tr>
                                    <td class="mono">{text(&row, "key")}</td>
                                    <td>{text(&row, "name")}</td>
                                    <td><StatusPill status=text(&row, "status")/></td>
                                    <td>
                                        <button class="btn small" on:click=move |_| selected.set(Some(open.clone()))>
                                            "Open"
                                        </button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}
    }
}

#[component]
fn PlanDetailBody(
    detail: PlanDetail,
    project_id: String,
    refresh: Callback<()>,
    spec_card: RwSignal<Option<String>>,
    tab: RwSignal<String>,
) -> impl IntoView {
    view! {
        <div data-testid="plan-detail">
        {move || match tab.get().as_str() {
            "baselines" => view! {
                <PlanBaselinesTab
                    baselines=detail.baselines.clone()
                    project_id=project_id.clone()
                    refresh=refresh
                />
            }.into_any(),
            "boards" => view! {
                <PlanBoardsTab project_id=project_id.clone()/>
            }.into_any(),
            "forecast" => view! {
                <PlanForecastTab
                    wbs=detail.wbs.clone()
                    baselines=detail.baselines.clone()
                    project_id=project_id.clone()
                />
            }.into_any(),
            "changes" => view! {
                <PlanChangesTab
                    registers=detail.registers.clone()
                    approvals=detail.approvals.clone()
                    baselines=detail.baselines.clone()
                    project_id=project_id.clone()
                    refresh=refresh
                />
            }.into_any(),
            _ => view! {
                <PlanWbsTab
                    wbs=detail.wbs.clone()
                    registers=detail.registers.clone()
                    project_id=project_id.clone()
                    refresh=refresh
                    spec_card=spec_card
                />
            }.into_any(),
        }}
        </div>
    }
}

#[component]
fn PlanWbsTab(
    wbs: Vec<Value>,
    registers: Vec<Value>,
    project_id: String,
    refresh: Callback<()>,
    spec_card: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let new_wbs_kind = RwSignal::new("deliverable".to_owned());
    let new_wbs_title = RwSignal::new(String::new());
    let new_wbs_card = RwSignal::new(String::new());
    let new_register_kind = RwSignal::new("risk".to_owned());
    let new_register_title = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);

    let create_wbs = {
        let project_id = project_id.clone();
        move |_| {
            let ctx = ctx;
            let project_id = project_id.clone();
            let kind = new_wbs_kind.get();
            let title = new_wbs_title.get();
            let card = new_wbs_card.get();
            let refresh = refresh;
            leptos::task::spawn_local(async move {
                // v1-p5-5: a work package names the card that executes it; the other kinds have
                // no executor, so the card field is not sent for them.
                let mut input = json!({ "project_id": project_id, "kind": kind, "title": title });
                if kind == "work_package" {
                    input["card_id"] = json!(card.trim());
                }
                match invoke_verbatim(ctx, "wbs.create", input).await {
                    Ok(_) => {
                        notice.set(Some("WBS node created.".to_owned()));
                        refresh.run(());
                    }
                    Err(text) => notice.set(Some(text)),
                }
            });
        }
    };
    let create_register = {
        let project_id = project_id.clone();
        move |_| {
            let ctx = ctx;
            let project_id = project_id.clone();
            let kind = new_register_kind.get();
            let title = new_register_title.get();
            let refresh = refresh;
            leptos::task::spawn_local(async move {
                match invoke_verbatim(
                    ctx,
                    "registers.create",
                    json!({ "project_id": project_id, "kind": kind, "title": title }),
                )
                .await
                {
                    Ok(_) => {
                        notice.set(Some("Register item created.".to_owned()));
                        refresh.run(());
                    }
                    Err(text) => notice.set(Some(text)),
                }
            });
        }
    };

    view! {
        {if project_id.is_empty() {
            view! { <Empty message="Choose a project to load its WBS.".to_owned()/> }.into_any()
        } else if !ctx.has_action("wbs.list") {
            view! { <p class="muted" role="note" data-testid="permission-absent">"wbs.list is not in this role's manifest, so the WBS is unavailable to your role."</p> }.into_any()
        } else if wbs.is_empty() {
            view! { <Empty message="This project has no WBS yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="plan-wbs">
                    <thead><tr><th>"Kind"</th><th>"Title"</th><th>"Parent"</th><th>"Card"</th><th>"Status"</th></tr></thead>
                    <tbody>
                        {wbs.into_iter().map(|row| {
                            let kind = text(&row, "kind");
                            let card = text(&row, "card_id");
                            let is_package = kind == "work_package" && !card.is_empty();
                            let open_card = card.clone();
                            view! {
                                <tr>
                                    <td>{kind}</td>
                                    <td>{text(&row, "title")}</td>
                                    <td class="mono">{text(&row, "parent_id")}</td>
                                    <td class="mono">
                                        {card}
                                        {is_package.then(|| view! {
                                            <button class="btn small"
                                                on:click=move |_| spec_card.set(Some(open_card.clone()))>
                                                "Spec"
                                            </button>
                                        })}
                                    </td>
                                    <td><StatusPill status=text(&row, "status")/></td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <div class="panel">
            <h3>"Add a WBS node"</h3>
            <label class="field">
                <span>"Kind"</span>
                <select class="input" on:change=move |event| new_wbs_kind.set(event_target_value(&event))>
                    <option value="deliverable">"deliverable"</option>
                    <option value="work_package">"work package"</option>
                    <option value="phase">"phase"</option>
                    <option value="milestone">"milestone"</option>
                </select></label>
            <label class="field">
                <span>"Title"</span>
                <input class="input" placeholder="what the node delivers"
                    on:input=move |event| new_wbs_title.set(event_target_value(&event))/></label>
            <label class="field">
                <span>"Card"</span>
                <input class="input mono" placeholder="the card a work package executes (its id)"
                    on:input=move |event| new_wbs_card.set(event_target_value(&event))/></label>
            <button class="btn" disabled=move || {
                    new_wbs_title.get().trim().is_empty()
                        || (new_wbs_kind.get() == "work_package"
                            && new_wbs_card.get().trim().is_empty())
                }
                on:click=create_wbs>"Add WBS node"</button>
            {move || notice.get().map(|text| view! {
                <p class="notice" role="alert">{text}</p>
            })}
        </div>

        <h2 id="registers">"Registers"</h2>
        {if project_id.is_empty() {
            view! { <Empty message="Choose a project to load its registers.".to_owned()/> }.into_any()
        } else if !ctx.has_action("registers.list") {
            view! { <p class="muted" role="note" data-testid="permission-absent">"registers.list is not in this role's manifest, so the registers are unavailable to your role."</p> }.into_any()
        } else if registers.is_empty() {
            view! { <Empty message="This project has no register item yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="plan-registers">
                    <thead><tr><th>"Kind"</th><th>"Code"</th><th>"Title"</th><th>"Status"</th><th>"Severity"</th></tr></thead>
                    <tbody>
                        {registers.into_iter().map(|row| view! {
                            <tr>
                                <td>{text(&row, "kind")}</td>
                                <td class="mono">{text(&row, "code")}</td>
                                <td>{text(&row, "title")}</td>
                                <td><StatusPill status=text(&row, "status")/></td>
                                <td>{text(&row, "severity")}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <div class="panel">
            <h3>"Add a register item"</h3>
            <label class="field">
                <span>"Kind"</span>
                <select class="input" on:change=move |event| new_register_kind.set(event_target_value(&event))>
                    <option value="risk">"risk"</option>
                    <option value="issue">"issue"</option>
                    <option value="assumption">"assumption"</option>
                    <option value="dependency">"dependency"</option>
                </select></label>
            <label class="field">
                <span>"Title"</span>
                <input class="input" placeholder="what the register records"
                    on:input=move |event| new_register_title.set(event_target_value(&event))/></label>
            <button class="btn" disabled=move || new_register_title.get().trim().is_empty()
                on:click=create_register>"Add register item"</button>
        </div>
    }
}

#[component]
fn PlanBaselinesTab(
    baselines: Vec<Value>,
    project_id: String,
    refresh: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let notice = RwSignal::new(Option::<String>::None);
    let take_baseline = {
        let project_id = project_id.clone();
        move |_| {
            let ctx = ctx;
            let project_id = project_id.clone();
            let refresh = refresh;
            leptos::task::spawn_local(async move {
                match invoke_verbatim(ctx, "baselines.take", json!({ "project_id": project_id }))
                    .await
                {
                    Ok(_) => {
                        notice.set(Some("Baseline taken.".to_owned()));
                        refresh.run(());
                    }
                    Err(text) => notice.set(Some(text)),
                }
            });
        }
    };

    view! {
        <h2 id="baselines">"Baselines"</h2>
        <p class="muted">"A baseline is a frozen, approved snapshot; a forecast never rewrites it."</p>
        <button class="btn small" on:click=take_baseline>"Take baseline"</button>
        {move || notice.get().map(|text| view! {
            <p class="notice" role="alert">{text}</p>
        })}
        {if project_id.is_empty() {
            view! { <Empty message="Choose a project to load its baselines.".to_owned()/> }.into_any()
        } else if !ctx.has_action("baselines.list") {
            view! { <p class="muted" role="note" data-testid="permission-absent">"baselines.list is not in this role's manifest, so the baselines are unavailable to your role."</p> }.into_any()
        } else if baselines.is_empty() {
            view! { <Empty message="This project has no baseline yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="plan-baselines">
                    <thead><tr><th>"Kind"</th><th>"Taken"</th><th>"Approved by"</th><th>"Taken by"</th><th>"Version"</th></tr></thead>
                    <tbody>
                        {baselines.into_iter().map(|row| view! {
                            <tr>
                                <td><StatusPill status=text(&row, "kind")/></td>
                                <td class="mono">{text(&row, "taken_at")}</td>
                                <td class="mono">{text(&row, "approved_by")}</td>
                                <td class="mono">{text(&row, "taken_by")}</td>
                                <td class="mono">{int(&row, "version").to_string()}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}
    }
}

#[component]
fn PlanForecastTab(wbs: Vec<Value>, baselines: Vec<Value>, project_id: String) -> impl IntoView {
    let scope = baselines
        .iter()
        .find(|row| text(row, "kind") == "scope")
        .cloned();
    let baseline_scope = scope
        .as_ref()
        .and_then(|row| row.get("snapshot"))
        .and_then(|snapshot| snapshot.get("wbs"))
        .and_then(Value::as_array)
        .map(Vec::len);
    let baseline_scope_label = match baseline_scope {
        Some(count) => format!("{count} WBS nodes frozen in the scope baseline"),
        None => "No scope baseline is recorded".to_owned(),
    };
    let baseline_kind_label = scope
        .as_ref()
        .map(|row| {
            format!(
                "{} baseline taken at {}",
                text(row, "kind"),
                text(row, "taken_at")
            )
        })
        .unwrap_or_else(|| "No baseline is recorded".to_owned());
    let current_scope = format!("{} WBS nodes from the current rows", wbs.len());
    let schedule = "computed from the current node dates; no node date is recorded".to_owned();
    let cost = "computed from the register and job rows; no priced cost row is recorded".to_owned();

    view! {
        <section class="panel" data-testid="plan-forecast">
            <h2 id="forecast">"Baseline vs forecast"</h2>
            {if project_id.is_empty() {
                view! { <Empty message="Choose a project to load its baseline and forecast.".to_owned()/> }.into_any()
            } else if wbs.is_empty() && baselines.is_empty() {
                view! { <Empty message="No WBS node or baseline is recorded for this project yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table">
                        <thead><tr><th>"Measure"</th><th>"Baseline"</th><th>"Forecast"</th></tr></thead>
                        <tbody>
                            <tr>
                                <td>"Scope"</td>
                                <td>{baseline_scope_label}</td>
                                <td>{current_scope}</td>
                            </tr>
                            <tr>
                                <td>"Schedule"</td>
                                <td>{baseline_kind_label}</td>
                                <td>{schedule}</td>
                            </tr>
                            <tr>
                                <td>"Cost"</td>
                                <td>"Frozen with the baseline snapshot"</td>
                                <td>{cost}</td>
                            </tr>
                        </tbody>
                    </table>
                }.into_any()
            }}
            <p class="muted">"A forecast is derived from current rows; a variance is not a change until change control (T10) approves it."</p>
        </section>
    }
}

#[component]
fn PlanBoardsTab(project_id: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let board_project_id = project_id.clone();
    let board = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let project_id = board_project_id.clone();
        async move {
            if project_id.is_empty() {
                return Ok(None);
            }
            let client = ctx.client();
            let view = client.get(&format!("/api/projects/{project_id}")).await?;
            let board_id = view
                .get("boards")
                .and_then(Value::as_array)
                .and_then(|rows| rows.first())
                .and_then(|row| row.get("id"))
                .and_then(Value::as_str)
                .map(str::to_owned);
            let Some(board_id) = board_id else {
                return Ok(None);
            };
            let board = client.get(&format!("/api/boards/{board_id}")).await?;
            let cards =
                get_all_pages(&client, &format!("/api/boards/{board_id}/cards?limit=200")).await?;
            Ok::<Option<(Value, Vec<Value>)>, ApiError>(Some((board, cards)))
        }
    });
    let retry = Callback::new(move |_| board.refetch());

    view! {
        {move || if project_id.is_empty() {
            view! { <Empty message="Choose a project to load its board.".to_owned()/> }.into_any()
        } else {
            match board.get() {
                None => view! { <p class="muted">"Loading this project's board…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(None)) => view! { <Empty message="This project has no board.".to_owned()/> }.into_any(),
                Some(Ok(Some((board, cards)))) => {
                    let board_name = board
                        .get("board")
                        .and_then(|value| value.get("name"))
                        .and_then(Value::as_str)
                        .unwrap_or("Board")
                        .to_owned();
                    let lanes = board
                        .get("lists")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    view! {
                        <section class="panel" data-testid="plan-board">
                            <h2 id="boards">{board_name}</h2>
                            {if lanes.is_empty() {
                                view! { <Empty message="This board has no lane yet.".to_owned()/> }.into_any()
                            } else {
                                lanes.into_iter().map(|entry| {
                                    let list = entry.get("list").cloned().unwrap_or(Value::Null);
                                    let list_id = text(&list, "id");
                                    let lane_name = text(&list, "name");
                                    let lane_cards: Vec<Value> = cards
                                        .iter()
                                        .filter(|card| text(card, "list_id") == list_id)
                                        .cloned()
                                        .collect();
                                    view! {
                                        <section class="panel">
                                            <h3>{lane_name}</h3>
                                            {if lane_cards.is_empty() {
                                                view! { <p class="muted">"No card in this lane."</p> }.into_any()
                                            } else {
                                                view! {
                                                    <table class="table" data-testid="plan-board-cards">
                                                        <thead><tr><th>"Card"</th><th>"Type"</th><th>"Assignee"</th></tr></thead>
                                                        <tbody>
                                                            {lane_cards.into_iter().map(|card| view! {
                                                                <tr>
                                                                    <td>{text(&card, "name")}</td>
                                                                    <td>{text(&card, "card_type_code")}</td>
                                                                    <td class="mono">{text(&card, "assignee_id")}</td>
                                                                </tr>
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                }.into_any()
                                            }}
                                        </section>
                                    }
                                }).collect_view().into_any()
                            }}
                        </section>
                    }.into_any()
                }
            }
        }}
    }
}

#[component]
fn PlanCadenceTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let programmes = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move {
            if !ctx.has_action("programmes.list") {
                return Ok(Vec::new());
            }
            read_all_rows(&ctx.client(), "programmes.list", json!({ "limit": 200 })).await
        }
    });
    let programme_id = RwSignal::new(String::new());
    Effect::new(move |_| {
        if let Some(Ok(rows)) = programmes.get()
            && programme_id.get_untracked().is_empty()
            && let Some(first) = rows.first()
        {
            programme_id.set(text(first, "id"));
        }
    });
    let refresh_counter = RwSignal::new(0u32);
    let cadences = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh_counter.get();
        let programme = programme_id.get();
        async move {
            if programme.is_empty() || !ctx.has_action("cadences.list") {
                return Ok(Vec::new());
            }
            read_all_rows(
                &ctx.client(),
                "cadences.list",
                json!({ "programme_id": programme }),
            )
            .await
        }
    });
    let retry_programmes = Callback::new(move |_| programmes.refetch());
    let retry_cadences = Callback::new(move |_| cadences.refetch());
    let refresh_cadences = Callback::new(move |_| {
        refresh_counter.update(|count| *count += 1);
    });

    view! {
        <section class="panel" data-testid="plan-cadence-panel">
            <h2 id="cadence">"Cadence"</h2>
            {if !ctx.has_action("programmes.list") {
                view! { <p class="muted" role="note" data-testid="permission-absent">"programmes.list is not in this role's manifest, so the cadence is unavailable to your role."</p> }.into_any()
            } else {
                match programmes.get() {
                    None => view! { <p class="muted">"Loading programmes…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_programmes/> }.into_any(),
                    Some(Ok(rows)) if rows.is_empty() => view! { <Empty message="No programme in this tenant yet.".to_owned()/> }.into_any(),
                    Some(Ok(rows)) => view! {
                        <label class="field">
                            <span>"Cadence programme"</span>
                            <select prop:value=move || programme_id.get()
                                on:change=move |event| programme_id.set(event_target_value(&event))>
                                {rows.into_iter().map(|row| {
                                    let id = text(&row, "id");
                                    let name = text(&row, "name");
                                    view! { <option value=id>{name}</option> }
                                }).collect_view()}
                            </select>
                        </label>
                    }.into_any(),
                }
            }}
            {move || if !ctx.has_action("cadences.list") {
                view! { <p class="muted" role="note" data-testid="permission-absent">"cadences.list is not in this role's manifest, so the cadences are unavailable to your role."</p> }.into_any()
            } else {
                match cadences.get() {
                    None => view! { <p class="muted">"Loading cadences…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_cadences/> }.into_any(),
                    Some(Ok(_)) if programme_id.get().is_empty() => view! {
                        <Empty message="Choose a programme to load its cadence rows.".to_owned()/>
                    }.into_any(),
                    Some(Ok(rows)) if rows.is_empty() => view! {
                        <Empty message="No cadence is recorded for this programme.".to_owned()/>
                    }.into_any(),
                    Some(Ok(rows)) => view! {
                        <table class="table" data-testid="plan-cadences">
                            <thead>
                                <tr><th>"Kind"</th><th>"Period"</th><th>"Timebox"</th><th>"State"</th><th>"Version"</th><th></th></tr>
                            </thead>
                            <tbody>
                                {rows.into_iter().map(|row| view! {
                                    <CadenceRow row=row refresh=refresh_cadences/>
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any(),
                }
            }}
            <p class="muted">"A PI plan is approved or returned by a person through cadences.approve_plan; a tranche is not a PI."</p>
        </section>
    }
}

#[component]
fn CadenceRow(row: Value, refresh: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let notice = RwSignal::new(Option::<String>::None);
    let id = text(&row, "id");
    let kind = text(&row, "kind");
    let can_decide = kind == "pi" && ctx.has_action("cadences.approve_plan");
    let starts_on = text(&row, "starts_on");
    let ends_on = text(&row, "ends_on");
    let timebox = if starts_on == "—" && ends_on == "—" {
        "—".to_owned()
    } else {
        format!("{starts_on} → {ends_on}")
    };
    let approve = {
        let id = id.clone();
        move |_| {
            let ctx = ctx;
            let id = id.clone();
            let refresh = refresh;
            leptos::task::spawn_local(async move {
                match invoke_verbatim(
                    ctx,
                    "cadences.approve_plan",
                    json!({ "cadence_id": id, "decision": "approve" }),
                )
                .await
                {
                    Ok(invocation) => {
                        let status = text(&invocation.output, "status");
                        notice.set(Some(format!("PI plan approved ({status}).")));
                        refresh.run(());
                    }
                    Err(text) => notice.set(Some(text)),
                }
            });
        }
    };
    let return_plan = {
        let id = id.clone();
        move |_| {
            let ctx = ctx;
            let id = id.clone();
            let refresh = refresh;
            leptos::task::spawn_local(async move {
                match invoke_verbatim(
                    ctx,
                    "cadences.approve_plan",
                    json!({ "cadence_id": id, "decision": "reject" }),
                )
                .await
                {
                    Ok(invocation) => {
                        let state = text(&invocation.output, "state");
                        notice.set(Some(format!("PI plan returned ({state}).")));
                        refresh.run(());
                    }
                    Err(text) => notice.set(Some(text)),
                }
            });
        }
    };

    view! {
        <tr>
            <td>{kind}</td>
            <td>{text(&row, "period")}</td>
            <td class="mono">{timebox}</td>
            <td><StatusPill status=text(&row, "state")/></td>
            <td class="num">{int(&row, "version").to_string()}</td>
            <td>
                {can_decide.then(move || view! {
                    <div>
                        <button class="btn small" data-testid="plan-cadence-approve" on:click=approve>
                            "Approve plan"
                        </button>
                        <button class="btn small" data-testid="plan-cadence-return" on:click=return_plan>
                            "Return plan"
                        </button>
                    </div>
                })}
                {move || notice.get().map(|text| view! {
                    <p class="notice" role="alert">{text}</p>
                })}
            </td>
        </tr>
    }
}

fn change_gate<'a>(approvals: &'a [Value], change_id: &str) -> Option<&'a Value> {
    approvals.iter().find(|row| {
        text(row, "gate") == "change"
            && row
                .get("description")
                .and_then(Value::as_str)
                .map(|description| description.contains(change_id))
                .unwrap_or(false)
    })
}

async fn decide_change(
    ctx: AppCtx,
    approval_id: String,
    decision: &'static str,
    note: String,
    notice: RwSignal<Option<String>>,
    refresh: Callback<()>,
) {
    let input = json!({
        "approval_id": approval_id,
        "decision": decision,
        "note": note,
    });
    match invoke_verbatim(ctx, "approvals.decide", input).await {
        Ok(_) => {
            notice.set(Some(match decision {
                "approve" => "Decision recorded: approved.".to_owned(),
                _ => "Decision recorded: returned.".to_owned(),
            }));
            refresh.run(());
        }
        Err(text) => notice.set(Some(text)),
    }
}

#[component]
fn ChangeDecisionPanel(
    approval_id: String,
    /// The gate's own stored question: it names the ids the approval covers.
    question: String,
    refresh: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let rationale = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);
    let approve = {
        let approval_id = approval_id.clone();
        move |_| {
            let ctx = ctx;
            let approval_id = approval_id.clone();
            let note = rationale.get();
            let refresh = refresh;
            let notice = notice;
            leptos::task::spawn_local(async move {
                decide_change(ctx, approval_id, "approve", note, notice, refresh).await;
            });
        }
    };
    let return_request = {
        let approval_id = approval_id.clone();
        move |_| {
            let ctx = ctx;
            let approval_id = approval_id.clone();
            let note = rationale.get();
            let refresh = refresh;
            let notice = notice;
            leptos::task::spawn_local(async move {
                decide_change(ctx, approval_id, "reject", note, notice, refresh).await;
            });
        }
    };

    view! {
        <div class="panel" data-testid="plan-change-decision">
            <p class="approval-question" data-testid="plan-change-question">{question}</p>
            <label class="field">
                <span>"Decision rationale"</span>
                <input
                    class="input"
                    placeholder="Why the request is approved or returned"
                    data-testid="plan-change-rationale"
                    on:input=move |event| rationale.set(event_target_value(&event))
                />
            </label>
            <div class="toolbar">
                <button class="btn small" data-testid="plan-change-approve" on:click=approve>
                    "Approve request"
                </button>
                <button class="btn small" data-testid="plan-change-return" on:click=return_request>
                    "Return for analysis"
                </button>
            </div>
            {move || notice.get().map(|text| view! {
                <p class="notice" role="alert" data-testid="plan-change-notice">{text}</p>
            })}
        </div>
    }
}

#[component]
fn PlanChangesTab(
    registers: Vec<Value>,
    approvals: Vec<Value>,
    baselines: Vec<Value>,
    project_id: String,
    refresh: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let baseline_options = baselines;
    let baseline_id = RwSignal::new(String::new());
    let title = RwSignal::new(String::new());
    let rationale = RwSignal::new(String::new());
    let impact = RwSignal::new(String::new());
    let binding_id = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);
    let changes: Vec<Value> = registers
        .into_iter()
        .filter(|row| text(row, "kind") == "change")
        .collect();
    let show_request = !project_id.is_empty();
    // `change_gate` ties a gate to its change by the question, so a pending gate without one is
    // named here: which change it belongs to is not in the reply.
    let withheld: Vec<(String, &'static str)> = approvals
        .iter()
        .filter(|row| text(row, "status") == "pending")
        .filter_map(|row| {
            let field = |key: &str| row.get(key).and_then(Value::as_str);
            crate::approvals::question_refusal(
                field("gate").unwrap_or_default(),
                field("description"),
                field("run_id"),
            )
            .map(|refusal| (text(row, "id"), refusal))
        })
        .collect();

    let submit = {
        let project_id = project_id.clone();
        move |_| {
            let ctx = ctx;
            let project_id = project_id.clone();
            let baseline = baseline_id.get();
            let title = title.get();
            let body = rationale.get();
            let binding = binding_id.get();
            let impact = impact.get();
            let refresh = refresh;
            leptos::task::spawn_local(async move {
                let Ok(impact) = impact.parse::<i64>() else {
                    notice.set(Some("cost impact must be a whole number".to_owned()));
                    return;
                };
                let input = json!({
                    "job_binding_id": binding,
                    "project_id": project_id,
                    "baseline_id": baseline,
                    "title": title,
                    "body": body,
                    // SPEC_V2 §5.5: the change carries a scope/schedule/cost/risk block. This
                    // form's single number is the cost delta, so it is sent under that key.
                    "impact": {"cost": impact},
                });
                match invoke_verbatim(ctx, "changes.request", input).await {
                    Ok(invocation) => {
                        let change = text(&invocation.output, "change_id");
                        let gate = text(&invocation.output, "approval_id");
                        notice.set(Some(format!("Change {change} requested (gate {gate}).")));
                        refresh.run(());
                    }
                    Err(text) => notice.set(Some(text)),
                }
            });
        }
    };

    view! {
        <section data-testid="plan-changes-panel">
            <h2 id="changes">"Change control"</h2>
            {withheld.into_iter().map(|(gate, refusal)| view! {
                <p class="notice" data-testid="plan-change-withheld">
                    {format!("A change gate is pending ({gate}). {refusal}")}
                </p>
            }).collect_view()}
            {if project_id.is_empty() {
                view! { <Empty message="Choose a project to load its change control.".to_owned()/> }.into_any()
            } else if changes.is_empty() {
                view! { <Empty message="No change request is recorded against this project.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table" data-testid="plan-changes">
                        <thead>
                            <tr><th>"ID"</th><th>"Change request"</th><th>"Baseline"</th><th>"Impact"</th><th>"Decision"</th><th>"Rationale"</th></tr>
                        </thead>
                        <tbody>
                            {changes.into_iter().map(|change| {
                                let change_id = text(&change, "id");
                                let gate = change_gate(&approvals, &change_id).cloned();
                                let gate_status = gate.as_ref().map(|row| text(row, "status"));
                                let decision_label = match gate_status.as_deref() {
                                    Some("approved") => "approved".to_owned(),
                                    Some("rejected") => "returned".to_owned(),
                                    Some("pending") => "pending".to_owned(),
                                    _ => text(&change, "status"),
                                };
                                let impact = change
                                    .get("meta")
                                    .and_then(|meta| meta.get("impact"))
                                    .map(|value| value.to_string())
                                    .unwrap_or_else(|| "—".to_owned());
                                let pending = gate_status.as_deref() == Some("pending")
                                    && ctx.has_action("approvals.decide");
                                // `change_gate` finds a gate by its question, so a gate whose
                                // question did not arrive is not offered for a decision.
                                let (approval_id, question) = gate
                                    .as_ref()
                                    .map(|row| (text(row, "id"), text(row, "description")))
                                    .unwrap_or_default();
                                view! {
                                    <tr>
                                        <td class="mono">{change_id}</td>
                                        <td>{text(&change, "title")}</td>
                                        <td class="mono">{text(&change, "baseline_ref")}</td>
                                        <td><small>{impact}</small></td>
                                        <td><StatusPill status=decision_label/></td>
                                        <td><small>{text(&change, "body")}</small></td>
                                    </tr>
                                    {pending.then(move || view! {
                                        <tr>
                                            <td colspan="6">
                                                <ChangeDecisionPanel approval_id=approval_id question=question refresh=refresh/>
                                            </td>
                                        </tr>
                                    })}
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any()
            }}
            {show_request.then(move || view! {
                <h3 id="change">"Request a change"</h3>
                <div class="panel">
                    <label class="field">
                        <span>"Baseline"</span>
                        <select class="input" on:change=move |event| baseline_id.set(event_target_value(&event))>
                            <option value="">"Choose the approved baseline"</option>
                            {baseline_options.into_iter().map(|row| {
                                let id = text(&row, "id");
                                let label = format!("{} · {}", text(&row, "kind"), id);
                                view! { <option value=id>{label}</option> }
                            }).collect_view()}
                        </select>
                    </label>
                    <label class="field">
                        <span>"PM job binding"</span>
                        <input class="input mono" placeholder="the PM's active binding id"
                            on:input=move |event| binding_id.set(event_target_value(&event))/></label>
                    <label class="field">
                        <span>"Title"</span>
                        <input class="input" placeholder="what changes"
                            on:input=move |event| title.set(event_target_value(&event))/></label>
                    <label class="field">
                        <span>"Rationale"</span>
                        <textarea class="input" placeholder="why this change is needed"
                            on:input=move |event| rationale.set(event_target_value(&event))></textarea></label>
                    <label class="field">
                        <span>"Cost impact"</span>
                        <input class="input mono" placeholder="1"
                            on:input=move |event| impact.set(event_target_value(&event))/></label>
                    <button class="btn" on:click=submit>"Request change"</button>
                    {move || notice.get().map(|text| view! {
                        <p class="notice" role="alert">{text}</p>
                    })}
                </div>
            })}
        </section>
    }
}
