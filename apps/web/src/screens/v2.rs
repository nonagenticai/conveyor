//! The V2 destinations: the shell's route targets for SPEC_V2 §10.5.
//!
//! T18 lands the route registry and the V2 destinations; each destination renders its real
//! screen, and the coverage record decides `exists` from the route and its spec (SPEC_V2
//! §10.5, D65). No fixture data is rendered — the reads are the app's existing
//! literal GETs (`/api/projects`, `/api/projects/{id}`, `/api/boards/{id}`,
//! `/api/boards/{id}/cards`) and the existing actions (`programmes.list`,
//! `inference_usage.report`).

use std::collections::HashMap;

use chrono::{Duration, Utc};
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use serde_json::{Value, json};

use crate::api::{ApiError, Client, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, age, fmt_int};
use crate::models::{
    BoardView, CardOut, PortfolioOut, ProgrammeOut, ProjectOut, ProjectView, UsageReport,
};
use crate::screens::org_chart::{refusal, select_value};
use crate::screens::v2_data::{int, read_rows, text};
use crate::sheet::{ActionSheet, RecordBinding, RecordSheet, manifest_actions};
use crate::state::AppCtx;

/// One project's 30-day inference spend, as the ledger grouped it.
#[derive(Clone, Debug, Default)]
struct Spend {
    cost_usd: String,
    priced: i64,
    unpriced: i64,
}

/// The Portfolio read: the tenant's projects, programmes and per-project spend.
#[derive(Clone, Debug, Default)]
struct PortfolioData {
    projects: Vec<ProjectOut>,
    programmes: Vec<ProgrammeOut>,
    portfolios: Vec<PortfolioOut>,
    spend: HashMap<String, Spend>,
    /// The server's in-flight set; `None` when `portfolio.in_flight` is absent from the
    /// manifest — the screen then names the absent read instead of deriving a count.
    in_flight: Option<InFlightView>,
    /// The WSJF-ranked backlog: open, un-carded WBS deliverables read live from `wbs.list`.
    /// The score is the server's computed value, never a client-side guess. conveyor#2095 UI.7.
    backlog: Vec<BacklogRow>,
}

/// One materialisable WBS row, ranked by the score the server computes on read.
#[derive(Clone, Debug, Default)]
struct BacklogRow {
    id: String,
    project_id: String,
    title: String,
    status: String,
    #[allow(dead_code)]
    job_size: i64,
    wsjf: f64,
}

/// `portfolio.in_flight`'s rows, as the screen renders them.
#[derive(Clone, Debug, Default, serde::Deserialize)]
struct InFlightView {
    #[serde(default)]
    items: Vec<InFlightItem>,
}

/// One in-flight project row.
#[derive(Clone, Debug, serde::Deserialize)]
struct InFlightItem {
    key: String,
    name: String,
    status: String,
}

/// The selected project's board and cards: L3 and L4 of the delivery view.
#[derive(Clone, Debug)]
struct DeliveryDetail {
    project: ProjectOut,
    board: Option<BoardView>,
    cards: Vec<CardOut>,
}

/// The Programme read: the programmes and the projects that roll up to them.
#[derive(Clone, Debug, Default)]
struct ProgrammeData {
    programmes: Vec<ProgrammeOut>,
    projects: Vec<ProjectOut>,
}

/// One opaque page from a literal GET or an action output.
fn page<T: serde::de::DeserializeOwned>(
    value: serde_json::Value,
    what: &str,
) -> Result<Page<T>, ApiError> {
    serde_json::from_value(value).map_err(|error| ApiError::Network(format!("{what}: {error}")))
}

/// Every project page, not only the first: `/api/projects` is a keyset page and the portfolio
/// must not silently truncate at 200.
pub(crate) async fn load_projects(client: &Client) -> Result<Vec<ProjectOut>, ApiError> {
    let mut projects = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..50 {
        let path = match cursor.as_deref() {
            Some(cursor) => format!("/api/projects?limit=200&cursor={cursor}"),
            None => "/api/projects?limit=200".to_owned(),
        };
        let page = page::<ProjectOut>(client.get(&path).await?, "projects")?;
        projects.extend(page.items);
        match page.next_cursor {
            Some(next) if !next.is_empty() => cursor = Some(next),
            _ => return Ok(projects),
        }
    }
    Ok(projects)
}

async fn load_portfolio(ctx: AppCtx) -> Result<PortfolioData, ApiError> {
    let client = ctx.client();
    let projects = load_projects(&client).await?;

    let mut programmes = Vec::new();
    if ctx.has_action("programmes.list")
        && let Ok(invocation) = client
            .invoke(
                "programmes.list",
                json!({ "limit": 200 }),
                InvokeOptions::default(),
            )
            .await
        && let Ok(parsed) = page::<ProgrammeOut>(invocation.output, "programmes")
    {
        programmes = parsed.items;
    }

    let mut spend = HashMap::new();
    if ctx.has_action("inference_usage.report") {
        let until = Utc::now();
        let since = until - Duration::days(30);
        let input = json!({
            "since": since.to_rfc3339(),
            "until": until.to_rfc3339(),
            "group_by": "project",
        });
        // A failed report is not "no spend": show the error rather than marking every row
        // "no priced call".
        let invocation = client
            .invoke("inference_usage.report", input, InvokeOptions::default())
            .await?;
        let report: UsageReport = serde_json::from_value(invocation.output)
            .map_err(|error| ApiError::Network(format!("usage report: {error}")))?;
        for row in report.rows {
            spend.insert(
                row.bucket,
                Spend {
                    cost_usd: row.cost_usd,
                    priced: row.priced_calls,
                    unpriced: row.unpriced_calls,
                },
            );
        }
    }

    let mut portfolios = Vec::new();
    if ctx.has_action("portfolios.list")
        && let Ok(invocation) = client
            .invoke(
                "portfolios.list",
                json!({ "limit": 200 }),
                InvokeOptions::default(),
            )
            .await
        && let Ok(parsed) = page::<PortfolioOut>(invocation.output, "portfolios")
    {
        portfolios = parsed.items;
    }

    // The in-flight set is a server read (#1454 P1): the client never derives it from the
    // project list. An absent action stays absent, so the panel can name it.
    let mut in_flight = None;
    if ctx.has_action("portfolio.in_flight") {
        match client
            .invoke("portfolio.in_flight", json!({}), InvokeOptions::default())
            .await
        {
            Ok(invocation) => {
                in_flight = Some(
                    serde_json::from_value::<InFlightView>(invocation.output)
                        .map_err(|error| ApiError::Network(format!("in-flight: {error}")))?,
                );
            }
            // A tenant with no portfolio row refuses the read (404). That is an empty set,
            // not a page failure: the action's server contract is out of this unit's scope.
            Err(ApiError::NotFound(_)) => in_flight = Some(InFlightView::default()),
            Err(error) => return Err(error),
        }
    }

    // The WSJF backlog (#2095 UI.7): every WBS node is read live from the tenant's own projects,
    // and the score is the server's computed `wsjf` field (computed on read, never stored). Only
    // the materialisable rows — an open deliverable with no card yet — enter the ranked backlog,
    // the same predicate `cadences.materialise` applies. No score and no row is invented here.
    let mut backlog = Vec::new();
    if ctx.has_action("wbs.list") {
        // One read per project, concurrent. The sequential loop cost one round-trip per project;
        // at the suite's tenant size it outlasted the portfolio screen's 10 s budget and reddened
        // the portfolio specs under load (measured 2026-12-12). One project's node read failing
        // must not blank the destination: its rows are omitted, never invented.
        let reads = projects.iter().map(|project| {
            let client = client.clone();
            let project_id = project.id.clone();
            async move {
                let rows = read_rows(&client, "wbs.list", json!({ "project_id": project_id }))
                    .await
                    .unwrap_or_default();
                (project_id, rows)
            }
        });
        for (project_id, rows) in futures_util::future::join_all(reads).await {
            for row in rows {
                let carded = row
                    .get("card_id")
                    .map(|value| !value.is_null())
                    .unwrap_or(false);
                let job_size = int(&row, "job_size");
                if text(&row, "kind") != "deliverable"
                    || text(&row, "status") != "open"
                    || carded
                    || job_size <= 0
                {
                    continue;
                }
                backlog.push(BacklogRow {
                    id: text(&row, "id"),
                    project_id: project_id.clone(),
                    title: text(&row, "title"),
                    status: text(&row, "status"),
                    job_size,
                    wsjf: row.get("wsjf").and_then(Value::as_f64).unwrap_or(0.0),
                });
            }
        }
        backlog.sort_by(|left, right| {
            right
                .wsjf
                .partial_cmp(&left.wsjf)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    Ok(PortfolioData {
        projects,
        programmes,
        portfolios,
        spend,
        in_flight,
        backlog,
    })
}

async fn load_delivery(ctx: AppCtx, id: &str) -> Result<DeliveryDetail, ApiError> {
    let client = ctx.client();
    let value = client.get(&format!("/api/projects/{id}")).await?;
    let view: ProjectView = serde_json::from_value(value)
        .map_err(|error| ApiError::Network(format!("project: {error}")))?;
    let board = view.boards.first().cloned();
    let mut board_view = None;
    let mut cards = Vec::new();
    if let Some(board) = &board {
        let value = client.get(&format!("/api/boards/{}", board.id)).await?;
        board_view = Some(
            serde_json::from_value::<BoardView>(value)
                .map_err(|error| ApiError::Network(format!("board: {error}")))?,
        );
        let value = client
            .get(&format!("/api/boards/{}/cards?limit=200", board.id))
            .await?;
        cards = page::<CardOut>(value, "cards")?.items;
    }
    Ok(DeliveryDetail {
        project: view.project,
        board: board_view,
        cards,
    })
}

async fn load_programmes(ctx: AppCtx) -> Result<ProgrammeData, ApiError> {
    if !ctx.has_action("programmes.list") {
        return Ok(ProgrammeData::default());
    }
    let client = ctx.client();
    let invocation = client
        .invoke(
            "programmes.list",
            json!({ "limit": 200 }),
            InvokeOptions::default(),
        )
        .await?;
    let programmes = page::<ProgrammeOut>(invocation.output, "programmes")?.items;
    let projects = load_projects(&client).await?;
    Ok(ProgrammeData {
        programmes,
        projects,
    })
}

fn meta_text(project: &ProjectOut, key: &str) -> Option<String> {
    project
        .meta
        .get(key)
        .and_then(|value| value.as_str())
        .map(str::to_owned)
}

/// The planned window from the project's own meta; both dates or nothing.
fn plan_label(project: &ProjectOut) -> String {
    match (
        meta_text(project, "plan_start"),
        meta_text(project, "plan_end"),
    ) {
        (Some(start), Some(end)) => format!("{start} → {end}"),
        _ => "no dated activity".to_owned(),
    }
}

/// A spend cell. A row with no priced call is `—*` with its count, never `$0`.
fn spend_label(spend: Option<&Spend>) -> (String, String) {
    match spend {
        None => ("—*".to_owned(), "no priced call".to_owned()),
        // The report may carry a zero row for a project with no calls; it is not an unpriced
        // count, it is the same honest "no priced call" as an absent row.
        Some(spend) if spend.priced == 0 && spend.unpriced == 0 => {
            ("—*".to_owned(), "no priced call".to_owned())
        }
        Some(spend) if spend.priced == 0 => {
            ("—*".to_owned(), format!("{} unpriced", spend.unpriced))
        }
        Some(spend) if spend.unpriced > 0 => (
            "—*".to_owned(),
            format!("{} priced · {} unpriced", spend.priced, spend.unpriced),
        ),
        Some(spend) => (
            format!("${}", spend.cost_usd),
            format!("{} priced", spend.priced),
        ),
    }
}

#[component]
pub(crate) fn NotYetLive(slice: &'static str, detail: &'static str) -> impl IntoView {
    view! {
        <div class="panel planned-panel">
            <h2>"Not yet live"</h2>
            <p class="muted">
                {format!("{detail} (owner: {slice}).")}
            </p>
        </div>
    }
}

#[component]
pub fn PortfolioScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let params = use_params_map();
    // `/portfolio/:programme_id` names the programme the view is scoped to; `/portfolio` leaves
    // it None. The parameter is consumed here so the route's URL means what it says.
    let programme_scope = move || {
        params
            .get()
            .get("programme_id")
            .filter(|id| !id.trim().is_empty())
    };
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load_portfolio(ctx).await }
    });
    let selected = RwSignal::new(None::<String>);
    let detail = LocalResource::new(move || {
        let id = selected.get();
        async move {
            match id {
                None => Ok(None),
                Some(id) => load_delivery(ctx, &id).await.map(Some),
            }
        }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="portfolio-title">
            <header class="screen-head">
                <div>
                    <h1 id="portfolio-title">"Portfolio"</h1>
                    <p class="muted">"The in-flight set and the L1–L4 delivery view, from the tenant's own rows."</p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(mut data)) => {
                    let scope = programme_scope();
                    if let Some(programme_id) = scope.as_deref() {
                        data.projects.retain(|project| {
                            project.programme_id.as_deref() == Some(programme_id)
                        });
                    }
                    view! {
                        <PortfolioBody data=data selected=selected detail=detail scoped=scope.is_some()/>
                    }.into_any()
                }
            }}
        </section>
    }
}

#[component]
fn PortfolioBody(
    data: PortfolioData,
    selected: RwSignal<Option<String>>,
    detail: LocalResource<Result<Option<DeliveryDetail>, ApiError>>,
    #[prop(optional)] scoped: bool,
) -> impl IntoView {
    let mut projects = data.projects;
    projects.sort_by(|left, right| left.key.cmp(&right.key));
    let programmes = data.programmes;
    let portfolios = data.portfolios;
    let spend = data.spend;
    let in_flight = data.in_flight;
    let backlog = data.backlog;
    // The in-flight lookup is taken before `in_flight` is consumed by the panel below; the
    // capacity table reads the same server set without a second call.
    let in_flight_status: HashMap<String, String> = in_flight
        .as_ref()
        .map(|set| {
            set.items
                .iter()
                .map(|item| (item.key.clone(), item.status.clone()))
                .collect()
        })
        .unwrap_or_default();
    let ctx = expect_context::<AppCtx>();
    let cadence_programmes: Vec<(String, String)> = programmes
        .iter()
        .map(|programme| (programme.id.clone(), programme.name.clone()))
        .collect();
    let cadence_programme = RwSignal::new(
        cadence_programmes
            .first()
            .map(|(id, _)| id.clone())
            .unwrap_or_default(),
    );
    let cadence_record = RwSignal::new(None::<RecordSel>);
    let credit_target = RwSignal::new(String::new());
    let sheet = RwSignal::new(None::<SheetOpen>);
    let cadences = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme = cadence_programme.get();
        async move {
            if programme.is_empty() || !ctx.has_action("cadences.list") {
                return Ok(Vec::new());
            }
            read_rows(
                &ctx.client(),
                "cadences.list",
                json!({ "programme_id": programme }),
            )
            .await
        }
    });
    let credits = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let cadence = credit_target.get();
        async move {
            if cadence.is_empty() || !ctx.has_action("cadences.credit_list") {
                return Ok(Vec::new());
            }
            read_rows(
                &ctx.client(),
                "cadences.credit_list",
                json!({ "cadence_id": cadence }),
            )
            .await
        }
    });
    let retry_cadences = Callback::new(move |_| cadences.refetch());
    let retry_credits = Callback::new(move |_| credits.refetch());
    let refresh_cadences = Callback::new(move |_| {
        cadences.refetch();
        credits.refetch();
    });
    let programme_name = |project: &ProjectOut| -> String {
        match project.programme_id.as_ref() {
            // D78: a project with no programme is a solo project of its portfolio.
            None => "solo".to_owned(),
            Some(id) => programmes
                .iter()
                .find(|programme| &programme.id == id)
                .map(|programme| programme.name.clone())
                .unwrap_or_else(|| "—".to_owned()),
        }
    };
    let portfolio_name = |project: &ProjectOut| -> String {
        project
            .portfolio_id
            .as_ref()
            .and_then(|id| portfolios.iter().find(|portfolio| &portfolio.id == id))
            .map(|portfolio| portfolio.name.clone())
            .unwrap_or_else(|| "—".to_owned())
    };
    let programme_count = |id: &str| {
        projects
            .iter()
            .filter(|project| project.programme_id.as_deref() == Some(id))
            .count()
    };
    let project_key = |id: &str| -> String {
        projects
            .iter()
            .find(|project| project.id == id)
            .map(|project| project.key.clone())
            .unwrap_or_else(|| "—".to_owned())
    };
    let project_rows = projects.clone();
    let programme_rows = programmes.clone();
    let portfolio_rows = portfolios.clone();
    let detail_retry = Callback::new(move |_| detail.refetch());

    view! {
        <div class="grid-3">
            <Tile label="Projects".to_owned() value=fmt_int(projects.len() as i64) detail="tenant rows".to_owned()/>
            {match in_flight.as_ref() {
                Some(set) => view! {
                    <Tile label="In flight".to_owned() value=fmt_int(set.items.len() as i64) detail="portfolio.in_flight".to_owned()/>
                }.into_any(),
                None => view! {
                    <Tile label="In flight".to_owned() value="—".to_owned() detail="portfolio.in_flight unavailable to this role".to_owned()/>
                }.into_any(),
            }}
            <Tile label="Programmes".to_owned() value=fmt_int(programmes.len() as i64) detail="tenant rows".to_owned()/>
        </div>
        {match in_flight {
            None => view! {
                <section class="panel" id="in-flight">
                    <header class="panel-head">
                        <h2>"In flight"</h2>
                    </header>
                    <p class="muted">
                        "portfolio.in_flight is unavailable to this role; no client-derived count is shown."
                    </p>
                </section>
            }.into_any(),
            Some(set) if set.items.is_empty() => view! {
                <section class="panel" id="in-flight">
                    <header class="panel-head">
                        <h2>"In flight"</h2>
                    </header>
                    <p class="muted">"No project is in flight."</p>
                </section>
            }.into_any(),
            Some(set) => view! {
                <section class="panel" id="in-flight">
                    <header class="panel-head">
                        <h2>"In flight"</h2>
                        <p class="muted">"portfolio.in_flight"</p>
                    </header>
                    <ul>
                        {set.items.into_iter().map(|item| view! {
                            <li>
                                <span class="mono">{item.key}</span> " · " {item.name} " "
                                <StatusPill status=item.status/>
                            </li>
                        }).collect_view()}
                    </ul>
                </section>
            }.into_any(),
        }}
        <h2 id="portfolios">"Portfolios"</h2>
        {if portfolio_rows.is_empty() {
            view! { <Empty message="No first-class portfolios in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table">
                    <thead>
                        <tr>
                            <th>"Key"</th><th>"Name"</th><th>"Status"</th><th>"Owner"</th><th>"Version"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {portfolio_rows.into_iter().map(|portfolio| {
                            let owner = portfolio.owner_user_id.unwrap_or_else(|| "—".to_owned());
                            view! {
                                <tr>
                                    <td class="mono">{portfolio.key}</td>
                                    <td>{portfolio.name}</td>
                                    <td><StatusPill status=portfolio.status/></td>
                                    <td class="mono">{owner}</td>
                                    <td>{fmt_int(portfolio.version)}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}
        <h2 id="l1">"L1 · Portfolio"</h2>
        {if project_rows.is_empty() {
            let message = if scoped {
                "No projects in this programme yet."
            } else {
                "No projects in this tenant yet."
            };
            view! { <Empty message=message.to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" id="l1-projects">
                    <thead>
                        <tr>
                            <th>"Key"</th><th>"Project"</th><th>"Status"</th><th>"Programme"</th>
                            <th>"Portfolio"</th><th>"Plan"</th><th>"Spend (30d)"</th><th></th>
                        </tr>
                    </thead>
                    <tbody>
                        {project_rows.into_iter().map(|project| {
                            let id = project.id.clone();
                            let plan = plan_label(&project);
                            let (amount, note) = spend_label(spend.get(&project.id));
                            let programme = programme_name(&project);
                            let portfolio = portfolio_name(&project);
                            view! {
                                <tr data-project-id=project.id.clone()>
                                    <td class="mono">{project.key.clone()}</td>
                                    <td>{project.name.clone()}</td>
                                    <td><StatusPill status=project.status.clone()/></td>
                                    <td>{programme}</td>
                                    <td>{portfolio}</td>
                                    <td>{plan}</td>
                                    <td>
                                        <span class="mono">{amount}</span>
                                        <span class="muted">" · "</span>
                                        <span class="muted">{note}</span>
                                    </td>
                                    <td>
                                        <button class="btn small" on:click=move |_| selected.set(Some(id.clone()))>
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
        <h2 id="l2">"L2 · Programme"</h2>
        {if programme_rows.is_empty() {
            view! {
                <NotYetLive
                    slice="T10"
                    detail="No programme is readable for this principal; the programme definition read is absent"
                />
            }.into_any()
        } else {
            view! {
                <table class="table">
                    <thead><tr><th>"Programme"</th><th>"Status"</th><th>"Projects"</th><th>"Owner"</th></tr></thead>
                    <tbody>
                        {programme_rows.into_iter().map(|programme| {
                            let count = programme_count(&programme.id);
                            let owner = programme.owner_user_id.clone().unwrap_or_else(|| "—".to_owned());
                            view! {
                                <tr>
                                    <td>{programme.name.clone()}</td>
                                    <td><StatusPill status=programme.status.clone()/></td>
                                    <td>{fmt_int(count as i64)}</td>
                                    <td class="mono">{owner}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}
        {move || match detail.get() {
            None => view! {
                <p class="muted">"Choose a project's Open to load its board and work packages."</p>
            }.into_any(),
            Some(Err(error)) => view! {
                <ErrorPanel error=error on_retry=detail_retry/>
            }.into_any(),
            Some(Ok(None)) => view! {
                <p class="muted">"Choose a project's Open to load its board and work packages."</p>
            }.into_any(),
            Some(Ok(Some(detail))) => view! {
                <DeliveryLevels detail=detail/>
            }.into_any(),
        }}
        // #2095 UI.7 — the WSJF-backlog tab: live ranked WBS rows, never a fixture. The read is
        // `wbs.list`; the score is the server's computed `wsjf` (never stored, never re-derived).
        <section class="panel" id="wsjf-backlog">
            <div class="panel-head">
                <h2>"WSJF backlog"</h2>
            </div>
            {if backlog.is_empty() {
                view! {
                    <p class="muted" data-testid="portfolio-wsjf-empty">
                        "No open deliverable carries the four WSJF inputs yet, so there is no ranked backlog to show. WSJF is computed on read from each node's business value, time criticality, risk reduction and job size; no score is invented here."
                    </p>
                }.into_any()
            } else {
                view! {
                    <table class="table" data-testid="portfolio-wsjf-backlog">
                        <thead>
                            <tr><th>"#"</th><th>"Item"</th><th>"Project"</th><th>"WSJF"</th><th>"Status"</th></tr>
                        </thead>
                        <tbody>
                            {backlog.iter().enumerate().map(|(index, row)| view! {
                                <tr data-wsjf-node=row.id.clone()>
                                    <td>{(index + 1).to_string()}</td>
                                    <td>{row.title.clone()}</td>
                                    <td class="mono">{project_key(&row.project_id)}</td>
                                    <td><strong>{format!("{:.2}", row.wsjf)}</strong></td>
                                    <td><StatusPill status=row.status.clone()/></td>
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any()
            }}
        </section>
        // #2095 UI.9 — the capacity tab reads live values: each project's open backlog (the same
        // WSJF read), its in-flight status (the server's `portfolio.in_flight`) and its priced
        // 30-day spend (the inference report). No percentage and no count is invented.
        <section class="panel" id="capacity">
            <div class="panel-head">
                <h2>"Capacity"</h2>
            </div>
            <p class="muted" data-testid="capacity-note">
                "There is no separate capacity action: the PI plan approval (cadences.approve_plan) is the capacity-commitment gate. Per-project spend (30 days) is the inference report in L1 above."
            </p>
            <table class="table" data-testid="portfolio-capacity">
                <thead>
                    <tr><th>"Project"</th><th>"Open backlog"</th><th>"In flight"</th><th>"Spend (30d)"</th></tr>
                </thead>
                <tbody>
                    {projects.iter().map(|project| {
                        let open = backlog.iter().filter(|row| row.project_id == project.id).count();
                        let status = in_flight_status
                            .get(&project.key)
                            .cloned()
                            .unwrap_or_else(|| "not in flight".to_owned());
                        let (amount, note) = spend_label(spend.get(&project.id));
                        view! {
                            <tr data-project-id=project.id.clone()>
                                <td class="mono">{project.key.clone()}</td>
                                <td>{open.to_string()}</td>
                                <td>{status}</td>
                                <td><span class="mono">{amount}</span> <span class="muted">{note}</span></td>
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
        </section>
        {move || (!cadence_programmes.is_empty()).then(|| view! {
            <section class="panel" id="cadence" data-testid="portfolio-cadence">
                <div class="panel-head">
                    <h2>"Cadence"</h2>
                </div>
                <label class="field">
                    <span>"Cadence programme"</span>
                    <select on:change=move |event| {
                        cadence_programme.set(select_value(&event));
                        credit_target.set(String::new());
                        cadence_record.set(None);
                    }>
                        {cadence_programmes
                            .iter()
                            .map(|(id, name)| view! { <option value=id.clone()>{name.clone()}</option> })
                            .collect_view()}
                    </select>
                </label>
                <div class="panel-head">
                    {move || ctx.has_action("cadences.create").then(|| {
                        let programme_id = cadence_programme.get();
                        view! {
                            <button
                                class="btn"
                                data-testid="create-cadence"
                                on:click=move |_| sheet.set(Some(SheetOpen {
                                    action: "cadences.create".to_owned(),
                                    binding: Some(RecordBinding {
                                        fields: vec![("programme_id".to_owned(), programme_id.clone())],
                                        version: Signal::derive(|| None::<i64>),
                                    }),
                                }))
                            >"Create cadence"</button>
                        }
                    })}
                </div>
                {move || if !ctx.has_action("cadences.list") {
                    view! {
                        <p class="muted" role="note">
                            "cadences.list is not in this role's manifest, so the cadence is unavailable to your role."
                        </p>
                    }.into_any()
                } else {
                    match cadences.get() {
                        None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_cadences/> }.into_any(),
                        Some(Ok(rows)) if rows.is_empty() => view! {
                            <Empty message="No cadence on this programme yet.".to_owned()/>
                        }.into_any(),
                        Some(Ok(rows)) => view! {
                            <table class="table" data-testid="portfolio-cadences">
                                <thead>
                                    <tr>
                                        <th>"Kind"</th><th>"Period"</th><th>"State"</th>
                                        <th>"Meeting type"</th><th>"Version"</th><th></th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows.into_iter().map(|row| {
                                        let record = RecordSel {
                                            version: version_of(&row).unwrap_or(0),
                                            title: format!("{} {}", dash(&row, "kind"), dash(&row, "period")),
                                            headline: dash(&row, "state"),
                                            fields: vec![
                                                ("id".to_owned(), dash(&row, "id")),
                                                ("cadence_id".to_owned(), dash(&row, "id")),
                                            ],
                                            candidates: manifest_actions(&ctx, &[
                                                "cadences.update",
                                                "cadences.delete",
                                                "cadences.approve_plan",
                                                "cadences.materialise",
                                                "cadences.credit_demo",
                                            ]),
                                        };
                                        let open = record.clone();
                                        let credit_id = dash(&row, "id");
                                        view! {
                                            <tr>
                                                <td>{dash(&row, "kind")}</td>
                                                <td>{dash(&row, "period")}</td>
                                                <td><StatusPill status=dash(&row, "state")/></td>
                                                <td>{dash(&row, "meeting_type_key")}</td>
                                                <td class="num">{version_of(&row).unwrap_or(0).to_string()}</td>
                                                <td>
                                                    <button
                                                        class="btn small"
                                                        data-testid="open-cadence"
                                                        on:click=move |_| cadence_record.set(Some(open.clone()))
                                                    >"Open"</button>
                                                    <button
                                                        class="btn small"
                                                        data-testid="cadence-credits"
                                                        on:click=move |_| credit_target.set(credit_id.clone())
                                                    >"Credits"</button>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any(),
                    }
                }}
                {move || cadence_record.get().map(|sel| {
                    let title = sel.title.clone();
                    let headline = sel.headline.clone();
                    let version = sel.version;
                    let binding = RecordBinding {
                        fields: sel.fields.clone(),
                        version: Signal::derive(move || Some(version)),
                    };
                    view! {
                        <div class="panel" data-testid="cadence-record">
                            <div class="panel-head">
                                <h4>"Cadence record"</h4>
                                <button class="btn small" on:click=move |_| cadence_record.set(None)>
                                    "Close"
                                </button>
                            </div>
                            <RecordSheet
                                title=Signal::derive(move || title.clone())
                                headline=Signal::derive(move || headline.clone())
                                version=Signal::derive(move || Some(version))
                                record=binding
                                actions=sel.candidates.clone()
                                on_refresh=refresh_cadences
                            />
                        </div>
                    }
                })}
                {move || (!credit_target.get().is_empty()).then(|| view! {
                    <section>
                        <h4>"Demo credits"</h4>
                        {move || if !ctx.has_action("cadences.credit_list") {
                            view! {
                                <p class="muted" role="note">"cadences.credit_list is not in this role's manifest."</p>
                            }.into_any()
                        } else {
                            match credits.get() {
                                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_credits/> }.into_any(),
                                Some(Ok(rows)) if rows.is_empty() => view! {
                                    <Empty message="No demo credit recorded for this cadence.".to_owned()/>
                                }.into_any(),
                                Some(Ok(rows)) => view! {
                                    <table class="table" data-testid="portfolio-credits">
                                        <thead>
                                            <tr><th>"Deliverable"</th><th>"Credited at"</th><th>"Version"</th></tr>
                                        </thead>
                                        <tbody>
                                            {rows.into_iter().map(|row| view! {
                                                <tr>
                                                    <td class="mono">{dash(&row, "deliverable_id")}</td>
                                                    <td>{dash(&row, "credited_at")}</td>
                                                    <td class="num">{version_of(&row).unwrap_or(0).to_string()}</td>
                                                </tr>
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                }.into_any(),
                            }
                        }}
                    </section>
                })}
            </section>
        })}
        {move || sheet.get().map(|open| {
            let action = open.action.clone();
            let binding = open.binding.clone();
            view! {
                <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                    <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                        <ActionSheet
                            action=action
                            binding=binding
                            on_refresh=Some(refresh_cadences)
                            on_close=Callback::new(move |_| sheet.set(None))
                        />
                    </div>
                </div>
            }
        })}
    }
}

#[component]
fn DeliveryLevels(detail: DeliveryDetail) -> impl IntoView {
    let board_name = detail
        .board
        .as_ref()
        .map(|board| board.board.name.clone())
        .unwrap_or_else(|| "no board".to_owned());
    let no_board = detail.board.is_none();
    let lists = detail
        .board
        .as_ref()
        .map(|board| board.lists.clone())
        .unwrap_or_default();
    let cards = detail.cards.clone();
    let lane_names: HashMap<String, String> = lists
        .iter()
        .map(|lane| (lane.list.id.clone(), lane.list.name.clone()))
        .collect();
    let card_lane = |list_id: &str| -> String {
        lane_names
            .get(list_id)
            .cloned()
            .unwrap_or_else(|| "—".to_owned())
    };
    let project = detail.project.clone();
    let card_rows = cards.clone();

    view! {
        <h2 id="l3">"L3 · Project"</h2>
        <section class="panel" aria-labelledby="l3-board">
            <h3 id="l3-board">{format!("{} · {}", project.key, project.name)}</h3>
            <p class="muted">{format!("Board: {board_name}")}</p>
            {if no_board {
                view! { <Empty message="This project has no board.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div class="grid-2">
                        {lists.into_iter().map(|lane| {
                            let lane_id = lane.list.id.clone();
                            let lane_cards = cards.iter().filter(|card| card.list_id == lane_id).cloned().collect::<Vec<_>>();
                            view! {
                                <section class="panel">
                                    <h4>{lane.list.name.clone()}</h4>
                                    <p class="muted">{format!("{} cards", lane_cards.len())}</p>
                                    {lane_cards.into_iter().map(|card| view! {
                                        <div class="row-card">
                                            <div class="row-title">{card.name.clone()}</div>
                                        </div>
                                    }).collect_view()}
                                </section>
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            }}
        </section>
        <h2 id="l4">"L4 · Work package"</h2>
        <section class="panel" aria-labelledby="l4-cards">
            <h3 id="l4-cards">"Work packages"</h3>
            {if card_rows.is_empty() {
                view! { <Empty message="No work packages on this board yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table">
                        <thead><tr><th>"Work package"</th><th>"Lane"</th><th>"Updated"</th><th></th></tr></thead>
                        <tbody>
                            {card_rows.into_iter().map(|card| {
                                let lane = card_lane(&card.list_id);
                                let updated = age(card.updated_at);
                                let href = format!("/card/{}", card.id);
                                view! {
                                    <tr>
                                        <td>{card.name.clone()}</td>
                                        <td>{lane}</td>
                                        <td>{updated}</td>
                                        <td><A href=href>"Open execution"</A></td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any()
            }}
        </section>
    }
}

#[component]
pub fn ProgrammeScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let has = move || ctx.has_action("programmes.list");
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load_programmes(ctx).await }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="programme-title">
            <header class="screen-head">
                <div>
                    <h1 id="programme-title">"Programme"</h1>
                    <p class="muted">"The programme definition read, from the tenant's rows."</p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || if !has() {
                view! {
                    <NotYetLive
                        slice="T10"
                        detail="programmes.list is unavailable to this role; the programme definition read is absent."
                    />
                }.into_any()
            } else {
                match data.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(data)) => view! { <ProgrammeBody data=data/> }.into_any(),
                }
            }}
        </section>
    }
}

/// One programme's benefits and, per benefit, the accountable seat the server resolves.
async fn load_benefits(
    ctx: AppCtx,
    programme: String,
) -> Result<Vec<(serde_json::Value, String)>, ApiError> {
    if programme.is_empty() {
        return Ok(Vec::new());
    }
    let client = ctx.client();
    let benefits = read_rows(
        &client,
        "benefits.list",
        json!({ "programme_id": programme }),
    )
    .await?;
    let mut out = Vec::new();
    for benefit in benefits {
        let id = text(&benefit, "id");
        let seat = if ctx.has_action("benefits.accountable_seat") {
            match client
                .invoke(
                    "benefits.accountable_seat",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => {
                    let seat = invocation.output;
                    let scope = seat["scope_id"].as_str().unwrap_or("—");
                    format!(
                        "{} · {} · {} {}",
                        text(&seat, "title"),
                        text(&seat, "holder_user_id"),
                        text(&seat, "scope_kind"),
                        scope
                    )
                }
                Err(error) => refusal(&error),
            }
        } else {
            "—".to_owned()
        };
        out.push((benefit, seat));
    }
    Ok(out)
}

/// One row selected for its record sheet: the identity, version and manifest-filtered actions.
#[derive(Clone, Debug)]
struct RecordSel {
    version: i64,
    title: String,
    headline: String,
    fields: Vec<(String, String)>,
    candidates: Vec<String>,
}

/// A sheet opened without a record: the action plus the values the screen pre-binds.
#[derive(Clone, Debug)]
struct SheetOpen {
    action: String,
    binding: Option<RecordBinding>,
}

/// A programme-scoped read, gated on the action's presence in this role's manifest.
async fn load_programme_read(
    ctx: AppCtx,
    action: &'static str,
    programme: String,
) -> Result<Vec<Value>, ApiError> {
    if programme.is_empty() || !ctx.has_action(action) {
        return Ok(Vec::new());
    }
    read_rows(&ctx.client(), action, json!({ "programme_id": programme })).await
}

/// A string cell, `—` when absent.
fn dash(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| "—".to_owned())
}

/// A numeric cell, `—` when absent.
fn num_dash(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_f64)
        .map(|value| value.to_string())
        .unwrap_or_else(|| "—".to_owned())
}

fn version_of(row: &Value) -> Option<i64> {
    row.get("version").and_then(Value::as_i64)
}

/// The record binding for a row: the `id` field and the action family's own id alias.
fn row_binding(row: &Value, alias: &str) -> Option<RecordBinding> {
    let id = dash(row, "id");
    if id == "—" {
        return None;
    }
    let version = version_of(row);
    Some(RecordBinding {
        fields: vec![("id".to_owned(), id.clone()), (alias.to_owned(), id)],
        version: Signal::derive(move || version),
    })
}

#[component]
fn ProgrammeBody(data: ProgrammeData) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let mut programmes = data.programmes;
    programmes.sort_by(|left, right| left.name.cmp(&right.name));
    let projects = data.projects;
    let names: Vec<(String, String)> = programmes
        .iter()
        .map(|programme| (programme.id.clone(), programme.name.clone()))
        .collect();
    let selected = RwSignal::new(names.first().map(|(id, _)| id.clone()).unwrap_or_default());
    let has_benefits = move || ctx.has_action("benefits.list");
    let has_tranches = move || ctx.has_action("tranches.list");
    let has_reviews = move || ctx.has_action("tranches.review_list");
    let has_map = move || ctx.has_action("benefits.link_list");
    let has_transitions = move || ctx.has_action("benefits.transition_list");
    let has_measurements = move || ctx.has_action("benefits.measurement_list");
    let has_profiles = move || ctx.has_action("stakeholders.profile_list");

    let benefits = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme = selected.get();
        async move { load_benefits(ctx, programme).await }
    });
    let tranches = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme = selected.get();
        async move { load_programme_read(ctx, "tranches.list", programme).await }
    });
    let reviews = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme = selected.get();
        async move { load_programme_read(ctx, "tranches.review_list", programme).await }
    });
    let links = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme = selected.get();
        async move { load_programme_read(ctx, "benefits.link_list", programme).await }
    });
    let transitions = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme = selected.get();
        async move { load_programme_read(ctx, "benefits.transition_list", programme).await }
    });
    let measurements = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme = selected.get();
        async move { load_programme_read(ctx, "benefits.measurement_list", programme).await }
    });
    let profiles = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme = selected.get();
        async move { load_programme_read(ctx, "stakeholders.profile_list", programme).await }
    });
    let retry_benefits = Callback::new(move |_| benefits.refetch());
    let retry_tranches = Callback::new(move |_| tranches.refetch());
    let retry_reviews = Callback::new(move |_| reviews.refetch());
    let retry_links = Callback::new(move |_| links.refetch());
    let retry_transitions = Callback::new(move |_| transitions.refetch());
    let retry_measurements = Callback::new(move |_| measurements.refetch());
    let retry_profiles = Callback::new(move |_| profiles.refetch());

    let tranche_record = RwSignal::new(None::<RecordSel>);
    let profile_record = RwSignal::new(None::<RecordSel>);
    let sheet = RwSignal::new(None::<SheetOpen>);
    let refresh_all = Callback::new(move |_| {
        benefits.refetch();
        tranches.refetch();
        reviews.refetch();
        links.refetch();
        transitions.refetch();
        measurements.refetch();
        profiles.refetch();
    });
    let count = |id: &str| {
        projects
            .iter()
            .filter(|project| project.programme_id.as_deref() == Some(id))
            .count()
    };

    view! {
        {if programmes.is_empty() {
            view! { <Empty message="No programmes in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table">
                    <thead><tr><th>"Programme"</th><th>"Status"</th><th>"Projects"</th><th>"Owner"</th><th>"Version"</th></tr></thead>
                    <tbody>
                        {programmes.into_iter().map(|programme| {
                            let projects = count(&programme.id);
                            let owner = programme.owner_user_id.clone().unwrap_or_else(|| "—".to_owned());
                            view! {
                                <tr>
                                    <td>{programme.name.clone()}</td>
                                    <td><StatusPill status=programme.status.clone()/></td>
                                    <td>{fmt_int(projects as i64)}</td>
                                    <td class="mono">{owner}</td>
                                    <td class="mono">{programme.version.to_string()}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}
        {move || (!names.is_empty()).then(|| view! {
            <section>
                <h2>"Programme definition"</h2>
                <label class="field">
                    <span>"Programme"</span>
                    <select on:change=move |event| selected.set(select_value(&event))>
                        {names
                            .iter()
                            .map(|(id, name)| view! { <option value=id.clone()>{name.clone()}</option> })
                            .collect_view()}
                    </select>
                </label>

                {move || has_benefits().then(|| view! {
                    <section>
                        <h3>"Benefits and their accountable seats"</h3>
                        {move || match benefits.get() {
                            None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_benefits/> }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <Empty message="No benefits on this programme yet.".to_owned()/>
                            }.into_any(),
                            Some(Ok(rows)) => view! {
                                <table class="table" data-testid="programme-benefits">
                                    <thead>
                                        <tr>
                                            <th>"Reference"</th>
                                            <th>"Outcome"</th>
                                            <th>"Accountable seat"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows
                                            .into_iter()
                                            .map(|(benefit, seat)| view! {
                                                <tr>
                                                    <td>{text(&benefit, "reference")}</td>
                                                    <td>{text(&benefit, "observable_outcome")}</td>
                                                    <td>{seat}</td>
                                                </tr>
                                            })
                                            .collect_view()}
                                    </tbody>
                                </table>
                            }.into_any(),
                        }}
                    </section>
                })}

                <section>
                    <div class="panel-head">
                        <h3>"Tranches"</h3>
                        {move || ctx.has_action("tranches.create").then(|| {
                            let programme_id = selected.get();
                            view! {
                                <button
                                    class="btn"
                                    data-testid="create-tranche"
                                    on:click=move |_| sheet.set(Some(SheetOpen {
                                        action: "tranches.create".to_owned(),
                                        binding: Some(RecordBinding {
                                            fields: vec![("programme_id".to_owned(), programme_id.clone())],
                                            version: Signal::derive(|| None::<i64>),
                                        }),
                                    }))
                                >"Create tranche"</button>
                            }
                        })}
                    </div>
                    {move || if !has_tranches() {
                        view! {
                            <p class="muted" role="note">
                                "tranches.list is not in this role's manifest, so the tranches are unavailable to your role."
                            </p>
                        }.into_any()
                    } else {
                        match tranches.get() {
                            None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_tranches/> }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <Empty message="No tranches on this programme yet.".to_owned()/>
                            }.into_any(),
                            Some(Ok(rows)) => view! {
                                <table class="table" data-testid="programme-tranches">
                                    <thead>
                                        <tr>
                                            <th>"Number"</th><th>"State"</th><th>"Review at"</th>
                                            <th>"Authorised at"</th><th>"Version"</th><th></th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|row| {
                                            let record = RecordSel {
                                                version: version_of(&row).unwrap_or(0),
                                                title: format!("Tranche {}", int(&row, "number")),
                                                headline: dash(&row, "state"),
                                                fields: vec![
                                                    ("id".to_owned(), dash(&row, "id")),
                                                    ("tranche_id".to_owned(), dash(&row, "id")),
                                                ],
                                                candidates: manifest_actions(&ctx, &[
                                                    "tranches.update",
                                                    "tranches.review",
                                                    "tranches.resume",
                                                    "tranches.authorise",
                                                    "tranches.retire",
                                                    "tranches.delete",
                                                ]),
                                            };
                                            let open = record.clone();
                                            view! {
                                                <tr>
                                                    <td class="mono">{int(&row, "number").to_string()}</td>
                                                    <td><StatusPill status=dash(&row, "state")/></td>
                                                    <td>{dash(&row, "review_at")}</td>
                                                    <td>{dash(&row, "authorised_at")}</td>
                                                    <td class="num">{version_of(&row).unwrap_or(0).to_string()}</td>
                                                    <td>
                                                        <button
                                                            class="btn small"
                                                            data-testid="open-tranche"
                                                            on:click=move |_| tranche_record.set(Some(open.clone()))
                                                        >"Open"</button>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any(),
                        }
                    }}
                    {move || tranche_record.get().map(|sel| {
                        let title = sel.title.clone();
                        let headline = sel.headline.clone();
                        let version = sel.version;
                        let binding = RecordBinding {
                            fields: sel.fields.clone(),
                            version: Signal::derive(move || Some(version)),
                        };
                        view! {
                            <div class="panel" data-testid="tranche-record">
                                <div class="panel-head">
                                    <h4>"Tranche record"</h4>
                                    <button class="btn small" on:click=move |_| tranche_record.set(None)>
                                        "Close"
                                    </button>
                                </div>
                                <RecordSheet
                                    title=Signal::derive(move || title.clone())
                                    headline=Signal::derive(move || headline.clone())
                                    version=Signal::derive(move || Some(version))
                                    record=binding
                                    actions=sel.candidates.clone()
                                    on_refresh=refresh_all
                                />
                            </div>
                        }
                    })}
                </section>

                <section>
                    <h3>"Tranche reviews"</h3>
                    {move || if !has_reviews() {
                        view! {
                            <p class="muted" role="note">
                                "tranches.review_list is not in this role's manifest, so the reviews are unavailable to your role."
                            </p>
                        }.into_any()
                    } else {
                        match reviews.get() {
                            None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_reviews/> }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <Empty message="No tranche review recorded on this programme yet.".to_owned()/>
                            }.into_any(),
                            Some(Ok(rows)) => view! {
                                <table class="table" data-testid="programme-tranche-reviews">
                                    <thead>
                                        <tr>
                                            <th>"Tranche"</th><th>"Decision"</th><th>"Reviewed by"</th>
                                            <th>"Reviewed at"</th><th>"Document"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|row| view! {
                                            <tr>
                                                <td class="mono">{dash(&row, "tranche_id")}</td>
                                                <td>{dash(&row, "decision")}</td>
                                                <td class="mono">{dash(&row, "reviewed_by")}</td>
                                                <td>{dash(&row, "reviewed_at")}</td>
                                                <td class="mono">{dash(&row, "document_id")}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any(),
                        }
                    }}
                </section>

                <section>
                    <div class="panel-head">
                        <h3>"Benefits map"</h3>
                        {move || ctx.has_action("benefits.link").then(|| {
                            let programme_id = selected.get();
                            view! {
                                <button
                                    class="btn"
                                    data-testid="link-benefit"
                                    on:click=move |_| sheet.set(Some(SheetOpen {
                                        action: "benefits.link".to_owned(),
                                        binding: Some(RecordBinding {
                                            fields: vec![("programme_id".to_owned(), programme_id.clone())],
                                            version: Signal::derive(|| None::<i64>),
                                        }),
                                    }))
                                >"Link benefit"</button>
                            }
                        })}
                    </div>
                    {move || if !has_map() {
                        view! {
                            <p class="muted" role="note">
                                "benefits.link_list is not in this role's manifest, so the map is unavailable to your role."
                            </p>
                        }.into_any()
                    } else {
                        match links.get() {
                            None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_links/> }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <Empty message="No benefit-map edge on this programme yet.".to_owned()/>
                            }.into_any(),
                            Some(Ok(rows)) => view! {
                                <table class="table" data-testid="programme-benefits-map">
                                    <thead>
                                        <tr>
                                            <th>"Benefit"</th><th>"Kind"</th><th>"Output"</th>
                                            <th>"Capability"</th><th>"Operational outcome"</th>
                                            <th>"Strategic objective"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|row| view! {
                                            <tr>
                                                <td class="mono">{dash(&row, "benefit_id")}</td>
                                                <td>{dash(&row, "kind")}</td>
                                                <td>{dash(&row, "output_ref")}</td>
                                                <td>{dash(&row, "capability_ref")}</td>
                                                <td>{dash(&row, "operational_outcome")}</td>
                                                <td>{dash(&row, "strategic_objective")}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any(),
                        }
                    }}
                </section>

                <section>
                    <div class="panel-head">
                        <h3>"Transitions and realisation"</h3>
                        {move || ctx.has_action("benefits.transition_upsert").then(|| view! {
                            <button
                                class="btn"
                                data-testid="record-transition"
                                on:click=move |_| sheet.set(Some(SheetOpen {
                                    action: "benefits.transition_upsert".to_owned(),
                                    binding: None,
                                }))
                            >"Record transition"</button>
                        })}
                    </div>
                    {move || if !has_transitions() {
                        view! {
                            <p class="muted" role="note">
                                "benefits.transition_list is not in this role's manifest, so the transitions are unavailable to your role."
                            </p>
                        }.into_any()
                    } else {
                        match transitions.get() {
                            None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_transitions/> }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <Empty message="No transition recorded on this programme yet.".to_owned()/>
                            }.into_any(),
                            Some(Ok(rows)) => view! {
                                <table class="table" data-testid="programme-transitions">
                                    <thead>
                                        <tr>
                                            <th>"Benefit"</th><th>"Baseline measured"</th><th>"Enacted"</th>
                                            <th>"Post measured"</th><th>"Retired"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|row| view! {
                                            <tr>
                                                <td class="mono">{dash(&row, "benefit_id")}</td>
                                                <td>{dash(&row, "baseline_measured_at")}</td>
                                                <td>{dash(&row, "enacted_at")}</td>
                                                <td>{dash(&row, "post_measured_at")}</td>
                                                <td>{dash(&row, "retired_at")}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any(),
                        }
                    }}
                </section>

                <section>
                    <div class="panel-head">
                        <h3>"Measurements"</h3>
                        {move || ctx.has_action("benefits.measure").then(|| view! {
                            <button
                                class="btn"
                                data-testid="record-measurement"
                                on:click=move |_| sheet.set(Some(SheetOpen {
                                    action: "benefits.measure".to_owned(),
                                    binding: None,
                                }))
                            >"Record measurement"</button>
                        })}
                    </div>
                    {move || if !has_measurements() {
                        view! {
                            <p class="muted" role="note">
                                "benefits.measurement_list is not in this role's manifest, so the readings are unavailable to your role."
                            </p>
                        }.into_any()
                    } else {
                        match measurements.get() {
                            None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_measurements/> }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <Empty message="No benefit reading on this programme yet.".to_owned()/>
                            }.into_any(),
                            Some(Ok(rows)) => view! {
                                <table class="table" data-testid="programme-measurements">
                                    <thead>
                                        <tr>
                                            <th>"Benefit"</th><th>"Kind"</th><th>"Target"</th>
                                            <th>"Actual"</th><th>"Unit"</th><th>"Method"</th>
                                            <th>"Measured"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|row| view! {
                                            <tr>
                                                <td class="mono">{dash(&row, "benefit_id")}</td>
                                                <td>{dash(&row, "kind")}</td>
                                                <td class="num">{num_dash(&row, "target_value")}</td>
                                                <td class="num">{num_dash(&row, "actual_value")}</td>
                                                <td>{dash(&row, "unit")}</td>
                                                <td>{dash(&row, "method")}</td>
                                                <td>{dash(&row, "measured_at")}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any(),
                        }
                    }}
                </section>

                <section>
                    <div class="panel-head">
                        <h3>"Stakeholder profiles"</h3>
                        {move || ctx.has_action("stakeholders.profile_create").then(|| {
                            let programme_id = selected.get();
                            view! {
                                <button
                                    class="btn"
                                    data-testid="create-stakeholder"
                                    on:click=move |_| sheet.set(Some(SheetOpen {
                                        action: "stakeholders.profile_create".to_owned(),
                                        binding: Some(RecordBinding {
                                            fields: vec![("programme_id".to_owned(), programme_id.clone())],
                                            version: Signal::derive(|| None::<i64>),
                                        }),
                                    }))
                                >"Add stakeholder profile"</button>
                            }
                        })}
                    </div>
                    {move || if !has_profiles() {
                        view! {
                            <p class="muted" role="note">
                                "stakeholders.profile_list is not in this role's manifest, so the profiles are unavailable to your role."
                            </p>
                        }.into_any()
                    } else {
                        match profiles.get() {
                            None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_profiles/> }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <Empty message="No stakeholder profile on this programme yet.".to_owned()/>
                            }.into_any(),
                            Some(Ok(rows)) => view! {
                                <table class="table" data-testid="programme-stakeholders">
                                    <thead>
                                        <tr>
                                            <th>"Name"</th><th>"Importance"</th><th>"Influence"</th>
                                            <th>"Interest"</th><th>"Exposure"</th><th>"Support"</th>
                                            <th>"Engagement target"</th><th></th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|row| {
                                            let record = RecordSel {
                                                version: version_of(&row).unwrap_or(0),
                                                title: dash(&row, "name"),
                                                headline: dash(&row, "support_level"),
                                                fields: vec![
                                                    ("id".to_owned(), dash(&row, "id")),
                                                    ("stakeholder_id".to_owned(), dash(&row, "id")),
                                                ],
                                                candidates: manifest_actions(&ctx, &[
                                                    "stakeholders.profile_update",
                                                    "stakeholders.profile_delete",
                                                ]),
                                            };
                                            let open = record.clone();
                                            view! {
                                                <tr>
                                                    <td>{dash(&row, "name")}</td>
                                                    <td>{dash(&row, "importance")}</td>
                                                    <td>{dash(&row, "influence")}</td>
                                                    <td>{dash(&row, "interest")}</td>
                                                    <td>{dash(&row, "exposure")}</td>
                                                    <td>{dash(&row, "support_level")}</td>
                                                    <td>{dash(&row, "engagement_target")}</td>
                                                    <td>
                                                        <button
                                                            class="btn small"
                                                            data-testid="open-stakeholder"
                                                            on:click=move |_| profile_record.set(Some(open.clone()))
                                                        >"Open"</button>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any(),
                        }
                    }}
                    {move || profile_record.get().map(|sel| {
                        let title = sel.title.clone();
                        let headline = sel.headline.clone();
                        let version = sel.version;
                        let binding = RecordBinding {
                            fields: sel.fields.clone(),
                            version: Signal::derive(move || Some(version)),
                        };
                        view! {
                            <div class="panel" data-testid="stakeholder-record">
                                <div class="panel-head">
                                    <h4>"Stakeholder record"</h4>
                                    <button class="btn small" on:click=move |_| profile_record.set(None)>
                                        "Close"
                                    </button>
                                </div>
                                <RecordSheet
                                    title=Signal::derive(move || title.clone())
                                    headline=Signal::derive(move || headline.clone())
                                    version=Signal::derive(move || Some(version))
                                    record=binding
                                    actions=sel.candidates.clone()
                                    on_refresh=refresh_all
                                />
                            </div>
                        }
                    })}
                </section>
            </section>
        })}
        {move || sheet.get().map(|open| {
            let action = open.action.clone();
            let binding = open.binding.clone();
            view! {
                <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                    <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                        <ActionSheet
                            action=action
                            binding=binding
                            on_refresh=Some(refresh_all)
                            on_close=Callback::new(move |_| sheet.set(None))
                        />
                    </div>
                </div>
            }
        })}
    }
}
