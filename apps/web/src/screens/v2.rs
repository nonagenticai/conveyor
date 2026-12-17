//! The V2 destinations: the shell's route targets for SPEC_V2 §10.5.
//!
//! T18 lands the route registry and the V2 destinations; each destination renders its real
//! screen, and the coverage record decides `exists` from the route and its spec (SPEC_V2
//! §10.5, D65). No fixture data is rendered — the reads are the app's existing
//! literal GETs (`/api/projects`, `/api/projects/{id}`, `/api/boards/{id}`,
//! `/api/boards/{id}/cards`) and the existing actions (`programmes.list`,
//! `inference_usage.report`).

use std::collections::{HashMap, HashSet};

use chrono::{Duration, Utc};
use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};
use serde_json::{Value, json};

use crate::api::{ApiError, Client, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, age, fmt_int};
use crate::models::{
    BoardView, CardOut, PortfolioOut, ProgrammeOut, ProjectOut, ProjectView, UsageReport,
};
use crate::screens::capability_scope::CapabilityScopeTab;
use crate::screens::org_chart::{refusal, select_value};
use crate::screens::outputs::ProgrammeDeliverables;
use crate::screens::scope::ScopeHeader;
use crate::screens::v2_data::{int, read_rows, text};
use crate::screens::walk_reads::WalkReads;
use crate::sheet::{ActionSheet, RecordBinding, RecordSheet, manifest_actions};
use crate::state::AppCtx;

/// One project's 30-day inference spend, as the ledger grouped it.
#[derive(Clone, Debug, Default)]
struct Spend {
    cost_usd: String,
    priced: i64,
    unpriced: i64,
}

/// One programme's 30-day inference spend, as `inference_usage.report group_by=programme`
/// returned it. The bucket is a programme id or `unattributed`; no spend is derived here.
#[derive(Clone, Debug, Default)]
struct ProgrammeSpend {
    bucket: String,
    calls: i64,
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
    /// The programme-grouped inference report for the metering panel. `None` when
    /// `inference_usage.report` is absent from the manifest — the panel then names its gate
    /// instead of rendering a zero.
    programme_spend: Option<Vec<ProgrammeSpend>>,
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
    let mut programme_spend = None;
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

        // The portfolio metering panel (#2735): the same ledger grouped by programme, so the
        // panel shows the measured spend for the selected programme (or every programme on the
        // unscoped route). An absent action stays `None` and the panel names its gate.
        let programme_input = json!({
            "since": since.to_rfc3339(),
            "until": until.to_rfc3339(),
            "group_by": "programme",
        });
        let invocation = client
            .invoke(
                "inference_usage.report",
                programme_input,
                InvokeOptions::default(),
            )
            .await?;
        let report: UsageReport = serde_json::from_value(invocation.output)
            .map_err(|error| ApiError::Network(format!("usage report (programme): {error}")))?;
        programme_spend = Some(
            report
                .rows
                .into_iter()
                .map(|row| ProgrammeSpend {
                    bucket: row.bucket,
                    calls: row.calls,
                    cost_usd: row.cost_usd,
                    priced: row.priced_calls,
                    unpriced: row.unpriced_calls,
                })
                .collect(),
        );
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
        programme_spend,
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

/// A spend cell. A row with no priced call is `—*` with its count, never a zero dollar.
fn spend_label(spend: Option<&Spend>) -> (String, String) {
    match spend {
        None => ("—*".to_owned(), "no priced call".to_owned()),
        Some(spend) => spend_label_values(&spend.cost_usd, spend.priced, spend.unpriced),
    }
}

fn spend_label_values(cost_usd: &str, priced: i64, unpriced: i64) -> (String, String) {
    // The report may carry a zero row for a project with no calls; it is not an unpriced
    // count, it is the same honest "no priced call" as an absent row.
    if priced == 0 && unpriced == 0 {
        ("—*".to_owned(), "no priced call".to_owned())
    } else if priced == 0 {
        ("—*".to_owned(), format!("{unpriced} unpriced"))
    } else if unpriced > 0 {
        (
            "—*".to_owned(),
            format!("{priced} priced · {unpriced} unpriced"),
        )
    } else {
        (format!("${cost_usd}"), format!("{priced} priced"))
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

// ── the portfolio workspace ─────────────────────────────────────────────────────────────────

/// The portfolio tabs: six URL-state sections; `tab=` is the URL facet and an unknown value
/// opens `overview`.
const PORTFOLIO_TABS: [(&str, &str); 6] = [
    ("overview", "Overview"),
    ("in-flight", "In flight"),
    ("dependencies", "Dependencies"),
    ("programme", "Programme"),
    ("backlog", "Backlog"),
    ("delivery", "Delivery"),
];

fn portfolio_tab(value: &str) -> String {
    if PORTFOLIO_TABS.iter().any(|(key, _)| *key == value) {
        value.to_owned()
    } else {
        "overview".to_owned()
    }
}

/// One typed project dependency edge, as `project_dependencies.list` returns it.
#[derive(Clone, Debug, Default)]
struct DependencyEdge {
    id: String,
    programme_id: Option<String>,
    from_project: String,
    to_project: String,
    kind: String,
}

/// Read every in-scope project's dependency edges concurrently (cap 4), deduplicate by edge id
/// and, when a programme scope is selected, keep only edges whose `programme_id` matches the
/// scope or that join two in-scope projects.
async fn load_dependencies(
    ctx: AppCtx,
    project_ids: Vec<String>,
    scope: Option<String>,
) -> Result<Vec<DependencyEdge>, ApiError> {
    let client = ctx.client();
    let in_scope: HashSet<String> = project_ids.iter().cloned().collect();
    let mut seen: HashSet<String> = HashSet::new();
    let mut edges: Vec<DependencyEdge> = Vec::new();
    for chunk in project_ids.chunks(4) {
        let reads = chunk.iter().map(|project_id| {
            let client = client.clone();
            let project_id = project_id.clone();
            async move {
                let rows = read_rows(
                    &client,
                    "project_dependencies.list",
                    json!({ "project_id": project_id }),
                )
                .await;
                (project_id, rows)
            }
        });
        let results = futures_util::future::join_all(reads).await;
        for (_project_id, rows) in results {
            for row in rows? {
                let id = text(&row, "id");
                if !seen.insert(id.clone()) {
                    continue;
                }
                let edge = DependencyEdge {
                    id,
                    programme_id: row
                        .get("programme_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    from_project: text(&row, "from_project"),
                    to_project: text(&row, "to_project"),
                    kind: text(&row, "kind"),
                };
                if let Some(scope_id) = scope.as_deref() {
                    let programme_matches = edge.programme_id.as_deref() == Some(scope_id);
                    let joins_in_scope = in_scope.contains(&edge.from_project)
                        && in_scope.contains(&edge.to_project);
                    if !programme_matches && !joins_in_scope {
                        continue;
                    }
                }
                edges.push(edge);
            }
        }
    }
    edges.sort_by(|left, right| {
        (&left.from_project, &left.to_project, &left.kind, &left.id).cmp(&(
            &right.from_project,
            &right.to_project,
            &right.kind,
            &right.id,
        ))
    });
    Ok(edges)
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
                    <p class="muted">"The in-flight set, typed dependencies and the L1–L4 delivery view, from the tenant's own rows."</p>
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
                        <PortfolioBody data=data selected=selected detail=detail scope=scope/>
                    }.into_any()
                }
            }}
        <WalkReads title="Portfolio (programme)".to_owned() actions=vec!["programmes.get"]/>
        </section>
    }
}

#[component]
fn PortfolioBody(
    data: PortfolioData,
    selected: RwSignal<Option<String>>,
    detail: LocalResource<Result<Option<DeliveryDetail>, ApiError>>,
    scope: Option<String>,
) -> impl IntoView {
    let query = use_query_map();
    let navigate = use_navigate();
    let initial = query.get_untracked();
    let tab = RwSignal::new(portfolio_tab(&initial.get("tab").unwrap_or_default()));
    let base_path = match scope.as_deref() {
        Some(id) => format!("/portfolio/{id}"),
        None => "/portfolio".to_owned(),
    };
    // The URL is the state in both directions: an external change (back button, deep link) sets
    // the signal, and the effect below mirrors a tab click back into the URL facet.
    Effect::new(move |_| {
        let query = query.get();
        let requested = portfolio_tab(&query.get("tab").unwrap_or_default());
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
    });
    Effect::new(move |_| {
        let tab = tab.get();
        let current = query.get_untracked();
        let current_tab = portfolio_tab(&current.get("tab").unwrap_or_default());
        if current_tab == tab {
            return;
        }
        let target = format!("{base_path}?tab={tab}");
        navigate(
            &target,
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });

    let mut projects = data.projects;
    projects.sort_by(|left, right| left.key.cmp(&right.key));
    let programmes = data.programmes;
    let portfolios = data.portfolios;
    let spend = data.spend;
    let programme_spend = data.programme_spend;
    let in_flight = data.in_flight;
    let backlog = data.backlog;
    let scoped = scope.is_some();
    let in_flight_status: HashMap<String, String> = in_flight
        .as_ref()
        .map(|set| {
            set.items
                .iter()
                .map(|item| (item.key.clone(), item.status.clone()))
                .collect()
        })
        .unwrap_or_default();
    let project_keys: HashMap<String, String> = projects
        .iter()
        .map(|project| (project.id.clone(), project.key.clone()))
        .collect();
    let cadence_programmes: Vec<(String, String)> = programmes
        .iter()
        .map(|programme| (programme.id.clone(), programme.name.clone()))
        .collect();
    let projects = StoredValue::new(projects);
    let programmes = StoredValue::new(programmes);
    let portfolios = StoredValue::new(portfolios);
    let spend = StoredValue::new(spend);
    let programme_spend = StoredValue::new(programme_spend);
    let in_flight = StoredValue::new(in_flight);
    let backlog = StoredValue::new(backlog);
    let in_flight_status = StoredValue::new(in_flight_status);
    let project_keys = StoredValue::new(project_keys);
    let ctx = expect_context::<AppCtx>();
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
    let detail_retry = Callback::new(move |_| detail.refetch());

    view! {
        <nav class="tabs" aria-label="Portfolio tabs">
            {PORTFOLIO_TABS
                .into_iter()
                .map(|(key, label)| {
                    let active = move || tab.get() == key;
                    view! {
                        <button
                            type="button"
                            class="tab"
                            class:selected=active
                            data-testid=format!("portfolio-tab-{key}")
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
        {move || match tab.get().as_str() {
            "in-flight" => view! {
                <InFlightPanel in_flight=in_flight.get_value()/>
            }.into_any(),
            "dependencies" => view! {
                <PortfolioDependencies
                    projects=projects.get_value()
                    programmes=programmes.get_value()
                    scope=scope.clone()
                />
            }.into_any(),
            "programme" => view! {
                <PortfolioProgrammeTab
                    projects=projects.get_value()
                    programmes=programmes.get_value()
                    portfolios=portfolios.get_value()
                    in_flight=in_flight.get_value()
                />
            }.into_any(),
            "backlog" => {
                let projects_now = projects.get_value();
                let backlog_now = backlog.get_value();
                let in_flight_status_now = in_flight_status.get_value();
                let spend_now = spend.get_value();
                let project_keys_now = project_keys.get_value();
                let cadence_programmes_now = cadence_programmes.clone();
                view! {
                    // #2095 UI.7 — the WSJF-backlog tab: live ranked WBS rows, never a fixture. The read is
                    // `wbs.list`; the score is the server's computed `wsjf` (never stored, never re-derived).
                    <section class="panel" id="wsjf-backlog">
                        <div class="panel-head">
                            <h2>"WSJF backlog"</h2>
                        </div>
                        {if backlog_now.is_empty() {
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
                                        {backlog_now.iter().enumerate().map(|(index, row)| {
                                            let project = project_keys_now
                                                .get(&row.project_id)
                                                .cloned()
                                                .unwrap_or_else(|| "—".to_owned());
                                            view! {
                                                <tr data-wsjf-node=row.id.clone()>
                                                    <td>{(index + 1).to_string()}</td>
                                                    <td>{row.title.clone()}</td>
                                                    <td class="mono">{project}</td>
                                                    <td><strong>{format!("{:.2}", row.wsjf)}</strong></td>
                                                    <td><StatusPill status=row.status.clone()/></td>
                                                </tr>
                                            }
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
                                {projects_now.iter().map(|project| {
                                    let open = backlog_now.iter().filter(|row| row.project_id == project.id).count();
                                    let status = in_flight_status_now
                                        .get(&project.key)
                                        .cloned()
                                        .unwrap_or_else(|| "not in flight".to_owned());
                                    let (amount, note) = spend_label(spend_now.get(&project.id));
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
                    {move || (!cadence_programmes_now.is_empty()).then(|| view! {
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
                                    {cadence_programmes_now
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
                }.into_any()
            }
            "delivery" => view! {
                <PortfolioDeliveryTab
                    projects=projects.get_value()
                    programmes=programmes.get_value()
                    portfolios=portfolios.get_value()
                    spend=spend.get_value()
                    selected=selected
                    detail=detail
                    detail_retry=detail_retry
                    scope=scope.clone()
                />
            }.into_any(),
            _ => view! {
                <PortfolioOverview
                    project_count=projects.get_value().len()
                    in_flight=in_flight.get_value()
                    programme_count=programmes.get_value().len()
                    scoped=scoped
                    programme_spend=programme_spend.get_value()
                    programmes=programmes.get_value()
                    scope=scope.clone()
                />
            }.into_any(),
        }}
    }
}

#[component]
fn InFlightPanel(in_flight: Option<InFlightView>) -> impl IntoView {
    view! {
        {match in_flight {
            None => view! {
                <section class="panel" id="in-flight" data-testid="in-flight-panel">
                    <header class="panel-head">
                        <h2>"In flight"</h2>
                    </header>
                    <p class="muted">
                        "portfolio.in_flight is unavailable to this role; no client-derived count is shown."
                    </p>
                </section>
            }.into_any(),
            Some(set) if set.items.is_empty() => view! {
                <section class="panel" id="in-flight" data-testid="in-flight-panel">
                    <header class="panel-head">
                        <h2>"In flight"</h2>
                    </header>
                    <p class="muted">"No project is in flight."</p>
                </section>
            }.into_any(),
            Some(set) => view! {
                <section class="panel" id="in-flight" data-testid="in-flight-panel">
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
    }
}

#[component]
fn PortfolioOverview(
    project_count: usize,
    in_flight: Option<InFlightView>,
    programme_count: usize,
    scoped: bool,
    programme_spend: Option<Vec<ProgrammeSpend>>,
    programmes: Vec<ProgrammeOut>,
    scope: Option<String>,
) -> impl IntoView {
    let empty_message = if project_count == 0 {
        Some(if scoped {
            "No projects in this programme yet."
        } else {
            "No projects in this tenant yet."
        })
    } else {
        None
    };
    view! {
        <div data-testid="portfolio-overview">
            <div class="grid-3">
                <Tile label="Projects".to_owned() value=fmt_int(project_count as i64) detail="tenant rows".to_owned()/>
                {match in_flight {
                    Some(set) => view! {
                        <Tile label="In flight".to_owned() value=fmt_int(set.items.len() as i64) detail="portfolio.in_flight".to_owned()/>
                    }.into_any(),
                    None => view! {
                        <Tile label="In flight".to_owned() value="—".to_owned() detail="portfolio.in_flight unavailable to this role".to_owned()/>
                    }.into_any(),
                }}
                <Tile label="Programmes".to_owned() value=fmt_int(programme_count as i64) detail="tenant rows".to_owned()/>
            </div>
            {empty_message.map(|message| view! { <Empty message=message.to_owned()/> })}
            <PortfolioMetering
                programme_spend=programme_spend
                programmes=programmes
                scope=scope
            />
        </div>
    }
}

/// The studio portfolio page's metering panel (#2735), scoped to the selected programme:
/// the ledger's `inference_usage.report group_by=programme` rows over the same 30-day window
/// as L1's per-project spend. An absent action names its manifest gate; a bucket with no
/// priced call renders `—*` with its count, never a zero dollar.
#[component]
fn PortfolioMetering(
    programme_spend: Option<Vec<ProgrammeSpend>>,
    programmes: Vec<ProgrammeOut>,
    scope: Option<String>,
) -> impl IntoView {
    let programme_names: HashMap<String, String> = programmes
        .into_iter()
        .map(|programme| (programme.id, programme.name))
        .collect();
    let scope_label = scope.as_ref().map(|id| {
        programme_names
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.clone())
    });
    let scope_id = scope.clone();
    let rows = programme_spend.map(|mut rows| {
        if let Some(id) = scope_id.as_deref() {
            rows.retain(|row| row.bucket == id);
        }
        rows.sort_by(|left, right| left.bucket.cmp(&right.bucket));
        rows
    });
    let subtitle = match &scope_label {
        Some(name) => {
            format!("Scoped to {name} · inference_usage.report · group_by=programme · 30 days")
        }
        None => "inference_usage.report · group_by=programme · 30 days".to_owned(),
    };
    view! {
        <section
            class="panel"
            id="portfolio-metering-panel"
            data-testid="portfolio-metering-panel"
        >
            <div class="panel-head">
                <h2>"Metering"</h2>
                <p class="muted">{subtitle}</p>
            </div>
            {match rows {
                None => view! {
                    <p class="muted" role="note" data-testid="portfolio-metering-gate">
                        "inference_usage.report is not in this role's manifest, so no programme spend is shown; no zero is invented."
                    </p>
                }.into_any(),
                Some(rows) if rows.is_empty() => {
                    let message = match &scope_label {
                        Some(name) => format!(
                            "No inference usage is recorded for {name} in the last 30 days; no zero is invented."
                        ),
                        None => "No inference usage is recorded in the last 30 days; no zero is invented.".to_owned(),
                    };
                    view! {
                        <p class="muted" data-testid="portfolio-metering-empty">{message}</p>
                    }.into_any()
                }
                Some(rows) => view! {
                    <table class="table" data-testid="portfolio-metering">
                        <thead>
                            <tr>
                                <th>"Programme"</th><th>"Calls"</th><th>"Priced calls"</th>
                                <th>"Unpriced calls"</th><th>"Spend (30d)"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {rows.into_iter().map(|row| {
                                let label = if row.bucket == "unattributed" {
                                    "unattributed".to_owned()
                                } else {
                                    programme_names
                                        .get(&row.bucket)
                                        .cloned()
                                        .unwrap_or_else(|| row.bucket.clone())
                                };
                                let (amount, note) =
                                    spend_label_values(&row.cost_usd, row.priced, row.unpriced);
                                view! {
                                    <tr data-programme-id=row.bucket.clone()>
                                        <td>{label}</td>
                                        <td class="num">{fmt_int(row.calls)}</td>
                                        <td class="num">{fmt_int(row.priced)}</td>
                                        <td class="num">{fmt_int(row.unpriced)}</td>
                                        <td>
                                            <span class="mono">{amount}</span>
                                            <span class="muted">" · "</span>
                                            <span class="muted">{note}</span>
                                        </td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                    <p class="muted">
                        "Spend is derived at read time from inference_call at the commercial price; an unpriced call is counted, never folded into free. The panel is scoped to the selected programme when the route names one."
                    </p>
                }.into_any(),
            }}
        </section>
    }
}

#[component]
fn PortfolioProgrammeTab(
    projects: Vec<ProjectOut>,
    programmes: Vec<ProgrammeOut>,
    portfolios: Vec<PortfolioOut>,
    in_flight: Option<InFlightView>,
) -> impl IntoView {
    let programme_counts: HashMap<String, usize> = programmes
        .iter()
        .map(|programme| {
            let count = projects
                .iter()
                .filter(|project| project.programme_id.as_deref() == Some(programme.id.as_str()))
                .count();
            (programme.id.clone(), count)
        })
        .collect();
    let programme_rows = programmes;
    let portfolio_rows = portfolios;
    view! {
        <div data-testid="portfolio-programme">
            <InFlightPanel in_flight=in_flight/>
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
                                let count = programme_counts.get(&programme.id).copied().unwrap_or(0);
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
        </div>
    }
}

#[component]
fn PortfolioDependencies(
    projects: Vec<ProjectOut>,
    programmes: Vec<ProgrammeOut>,
    scope: Option<String>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let available = ctx.has_action("project_dependencies.list");
    let fixed_scope = scope.is_some();
    let options: Vec<(String, String)> = match scope.as_deref() {
        Some(id) => vec![(
            id.to_owned(),
            programmes
                .iter()
                .find(|programme| programme.id == id)
                .map(|programme| programme.name.clone())
                .unwrap_or_else(|| id.to_owned()),
        )],
        None => programmes
            .iter()
            .map(|programme| (programme.id.clone(), programme.name.clone()))
            .collect(),
    };
    let selected = RwSignal::new(scope.clone().unwrap_or_default());
    let project_labels: HashMap<String, (String, String)> = projects
        .iter()
        .map(|project| {
            (
                project.id.clone(),
                (project.key.clone(), project.name.clone()),
            )
        })
        .collect();
    let project_labels = StoredValue::new(project_labels);
    let projects_store = StoredValue::new(projects);
    let edges = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let chosen = selected.get();
        async move {
            if !available {
                return Ok(Vec::new());
            }
            let all = projects_store.get_value();
            let (ids, filter_scope): (Vec<String>, Option<String>) = if chosen.is_empty() {
                (all.iter().map(|project| project.id.clone()).collect(), None)
            } else {
                (
                    all.iter()
                        .filter(|project| project.programme_id.as_deref() == Some(chosen.as_str()))
                        .map(|project| project.id.clone())
                        .collect(),
                    Some(chosen),
                )
            };
            load_dependencies(ctx, ids, filter_scope).await
        }
    });
    let retry = Callback::new(move |_| edges.refetch());
    view! {
        <section class="panel" id="dependencies" data-testid="portfolio-dependencies">
            <div class="panel-head">
                <h2>"Dependencies"</h2>
                <p class="muted">"project_dependencies.list"</p>
            </div>
            {if !available {
                view! {
                    <p class="muted" role="note" data-testid="dependencies-absent">
                        "project_dependencies.list is not in this role's manifest, so no dependency edge is shown."
                    </p>
                }.into_any()
            } else {
                view! {
                    {(!fixed_scope && !options.is_empty()).then(|| {
                        let option_rows = options
                            .iter()
                            .map(|(id, name)| view! { <option value=id.clone()>{name.clone()}</option> })
                            .collect_view();
                        view! {
                            <label class="field">
                                <span>"Dependency programme"</span>
                                <select
                                    data-testid="dependency-programme"
                                    prop:value=move || selected.get()
                                    on:change=move |event| selected.set(select_value(&event))
                                >
                                    <option value="">"All programmes"</option>
                                    {option_rows}
                                </select>
                            </label>
                        }
                    })}
                    {move || match edges.get() {
                        None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                        Some(Ok(list)) if list.is_empty() => view! {
                            <p class="muted" data-testid="dependencies-empty">
                                "No dependency edge is recorded for this scope."
                            </p>
                        }.into_any(),
                        Some(Ok(list)) => {
                            let labels = project_labels.get_value();
                            view! {
                                <table class="table" data-testid="dependencies-table">
                                    <thead>
                                        <tr><th>"From"</th><th>"To"</th><th>"Kind"</th></tr>
                                    </thead>
                                    <tbody>
                                        {list.into_iter().map(|edge| {
                                            let from = labels
                                                .get(&edge.from_project)
                                                .map(|(key, name)| format!("{key} · {name}"))
                                                .unwrap_or_else(|| edge.from_project.clone());
                                            let to = labels
                                                .get(&edge.to_project)
                                                .map(|(key, name)| format!("{key} · {name}"))
                                                .unwrap_or_else(|| edge.to_project.clone());
                                            view! {
                                                <tr
                                                    data-testid="dependency-edge"
                                                    data-edge-id=edge.id.clone()
                                                    data-from=edge.from_project.clone()
                                                    data-to=edge.to_project.clone()
                                                >
                                                    <td class="mono">{from}</td>
                                                    <td class="mono">{to}</td>
                                                    <td><span class="mono">{edge.kind.clone()}</span></td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                }.into_any()
            }}
        </section>
    }
}

#[component]
fn PortfolioDeliveryTab(
    projects: Vec<ProjectOut>,
    programmes: Vec<ProgrammeOut>,
    portfolios: Vec<PortfolioOut>,
    spend: HashMap<String, Spend>,
    selected: RwSignal<Option<String>>,
    detail: LocalResource<Result<Option<DeliveryDetail>, ApiError>>,
    detail_retry: Callback<()>,
    scope: Option<String>,
) -> impl IntoView {
    let programme_options: Vec<(String, String)> = match scope.as_deref() {
        Some(id) => programmes
            .iter()
            .filter(|programme| programme.id == id)
            .map(|programme| (programme.id.clone(), programme.name.clone()))
            .collect(),
        None => programmes
            .iter()
            .map(|programme| (programme.id.clone(), programme.name.clone()))
            .collect(),
    };
    let initial_programme = match scope.as_deref() {
        Some(id) => id.to_owned(),
        None => programme_options
            .first()
            .map(|(id, _)| id.clone())
            .unwrap_or_default(),
    };
    let level = RwSignal::new("portfolio".to_owned());
    let delivery_programme = RwSignal::new(initial_programme);
    let delivery_project = RwSignal::new(String::new());
    let programme_names: HashMap<String, String> = programmes
        .iter()
        .map(|programme| (programme.id.clone(), programme.name.clone()))
        .collect();
    let portfolio_names: HashMap<String, String> = portfolios
        .into_iter()
        .map(|portfolio| (portfolio.id, portfolio.name))
        .collect();
    let programmes_store = StoredValue::new(programmes);
    let programme_options = StoredValue::new(programme_options);
    let programme_names = StoredValue::new(programme_names);
    let portfolio_names = StoredValue::new(portfolio_names);
    let projects_store = StoredValue::new(projects);
    let spend_store = StoredValue::new(spend);
    let visible_projects = move || -> Vec<ProjectOut> {
        let level_now = level.get();
        let programme_now = delivery_programme.get();
        let project_now = delivery_project.get();
        let all = projects_store.get_value();
        match level_now.as_str() {
            "programme" => all
                .into_iter()
                .filter(|project| {
                    programme_now.is_empty()
                        || project.programme_id.as_deref() == Some(programme_now.as_str())
                })
                .collect(),
            "project" => all
                .into_iter()
                .filter(|project| {
                    if !project_now.is_empty() {
                        project.id == project_now
                    } else {
                        programme_now.is_empty()
                            || project.programme_id.as_deref() == Some(programme_now.as_str())
                    }
                })
                .collect(),
            _ => all,
        }
    };
    let visible_programmes = move || -> Vec<ProgrammeOut> {
        let level_now = level.get();
        if level_now == "portfolio" {
            programmes_store.get_value()
        } else {
            let programme_now = delivery_programme.get();
            programmes_store
                .get_value()
                .into_iter()
                .filter(|programme| programme_now.is_empty() || programme.id == programme_now)
                .collect()
        }
    };
    view! {
        <div data-testid="portfolio-delivery">
            <div class="panel-head">
                <h2 id="delivery">"Delivery"</h2>
            </div>
            <label class="field">
                <span>"Level"</span>
                <select
                    data-testid="delivery-level"
                    prop:value=move || level.get()
                    on:change=move |event| level.set(select_value(&event))
                >
                    <option value="portfolio">"Portfolio"</option>
                    <option value="programme">"Programme"</option>
                    <option value="project">"Project"</option>
                </select>
            </label>
            {move || (level.get() != "portfolio").then(|| {
                let options = programme_options.get_value();
                view! {
                    <label class="field">
                        <span>"Delivery programme"</span>
                        <select
                            data-testid="delivery-programme"
                            prop:value=move || delivery_programme.get()
                            on:change=move |event| {
                                delivery_programme.set(select_value(&event));
                                delivery_project.set(String::new());
                            }
                        >
                            {options.into_iter().map(|(id, name)| view! {
                                <option value=id>{name}</option>
                            }).collect_view()}
                        </select>
                    </label>
                }
            })}
            {move || (level.get() == "project").then(|| {
                let programme_now = delivery_programme.get();
                let options: Vec<(String, String)> = projects_store
                    .get_value()
                    .into_iter()
                    .filter(|project| {
                        programme_now.is_empty()
                            || project.programme_id.as_deref() == Some(programme_now.as_str())
                    })
                    .map(|project| (project.id, project.name))
                    .collect();
                view! {
                    <label class="field">
                        <span>"Delivery project"</span>
                        <select
                            data-testid="delivery-project"
                            prop:value=move || delivery_project.get()
                            on:change=move |event| {
                                let id = select_value(&event);
                                delivery_project.set(id.clone());
                                if !id.is_empty() {
                                    selected.set(Some(id));
                                }
                            }
                        >
                            <option value="">"Choose a project"</option>
                            {options.into_iter().map(|(id, name)| view! {
                                <option value=id>{name}</option>
                            }).collect_view()}
                        </select>
                    </label>
                }
            })}
            <h2 id="l1">"L1 · Portfolio"</h2>
            {move || {
                let rows = visible_projects();
                if rows.is_empty() {
                    let scoped_now = scope.is_some() || level.get() != "portfolio";
                    let message = if scoped_now {
                        "No projects in this programme yet."
                    } else {
                        "No projects in this tenant yet."
                    };
                    view! { <Empty message=message.to_owned()/> }.into_any()
                } else {
                    let names = programme_names.get_value();
                    let portfolios_now = portfolio_names.get_value();
                    let spend_now = spend_store.get_value();
                    view! {
                        <table class="table" id="l1-projects">
                            <thead>
                                <tr>
                                    <th>"Key"</th><th>"Project"</th><th>"Status"</th><th>"Programme"</th>
                                    <th>"Portfolio"</th><th>"Plan"</th><th>"Spend (30d)"</th><th></th>
                                </tr>
                            </thead>
                            <tbody>
                                {rows.into_iter().map(|project| {
                                    let id = project.id.clone();
                                    let plan = plan_label(&project);
                                    let (amount, note) = spend_label(spend_now.get(&project.id));
                                    let programme = match project.programme_id.as_ref() {
                                        None => "solo".to_owned(),
                                        Some(programme_id) => names
                                            .get(programme_id)
                                            .cloned()
                                            .unwrap_or_else(|| "—".to_owned()),
                                    };
                                    let portfolio = project
                                        .portfolio_id
                                        .as_ref()
                                        .and_then(|portfolio_id| portfolios_now.get(portfolio_id).cloned())
                                        .unwrap_or_else(|| "—".to_owned());
                                    let open_id = id.clone();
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
                                                <button
                                                    class="btn small"
                                                    on:click=move |_| {
                                                        delivery_project.set(open_id.clone());
                                                        selected.set(Some(open_id.clone()));
                                                    }
                                                >
                                                    "Open"
                                                </button>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any()
                }
            }}
            <h2 id="l2">"L2 · Programme"</h2>
            {move || {
                let rows = visible_programmes();
                if rows.is_empty() {
                    view! {
                        <NotYetLive
                            slice="T10"
                            detail="No programme is readable for this principal; the programme definition read is absent"
                        />
                    }.into_any()
                } else {
                    let all_projects = projects_store.get_value();
                    view! {
                        <table class="table">
                            <thead><tr><th>"Programme"</th><th>"Status"</th><th>"Projects"</th><th>"Owner"</th></tr></thead>
                            <tbody>
                                {rows.into_iter().map(|programme| {
                                    let count = all_projects
                                        .iter()
                                        .filter(|project| {
                                            project.programme_id.as_deref() == Some(programme.id.as_str())
                                        })
                                        .count();
                                    let owner = programme
                                        .owner_user_id
                                        .clone()
                                        .unwrap_or_else(|| "—".to_owned());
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
                }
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
        </div>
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

// ── the programme workspace ────────────────────────────────────────────────────────────────

/// The workspace tabs: the MSP surface plus the two registers a programme manager reads first
/// (its outputs and its RAID rows). `tab=` is the URL facet; an unknown value is `overview`.
const PROGRAMME_TABS: [(&str, &str); 7] = [
    ("overview", "Overview"),
    ("scope", "Capability scope"),
    ("tranches", "Tranches & reviews"),
    ("benefits", "Benefits"),
    ("stakeholders", "Stakeholders"),
    ("outputs", "Outputs"),
    ("registers", "Registers"),
];

fn programme_tab(value: &str) -> String {
    if PROGRAMME_TABS.iter().any(|(key, _)| *key == value) {
        value.to_owned()
    } else {
        "overview".to_owned()
    }
}

/// The page envelope: `programmes.list` absent is the typed not-yet-live gate; a read error is
/// the retry panel; otherwise the body owns the index and the workspace.
#[component]
fn ProgrammeBody(data: ProgrammeData) -> impl IntoView {
    let query = use_query_map();
    let navigate = use_navigate();
    let mut programmes = data.programmes;
    programmes.sort_by(|left, right| left.name.cmp(&right.name));
    let programmes = StoredValue::new(programmes);
    let projects = StoredValue::new(data.projects);
    let initial = query.get_untracked();
    let selected = RwSignal::new(initial.get("programme").unwrap_or_default());
    let tab = RwSignal::new(programme_tab(&initial.get("tab").unwrap_or_default()));
    // The URL is the state in both directions: an external change (the back button, a pasted
    // deep link) sets the signals, and the effect below mirrors a signal change back into it.
    Effect::new(move |_| {
        let query = query.get();
        let id = query.get("programme").unwrap_or_default();
        let requested = programme_tab(&query.get("tab").unwrap_or_default());
        if id != selected.get_untracked() {
            selected.set(id);
        }
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
    });
    // The URL mirrors the selected programme and tab, so the workspace's state is a link. The
    // crumb "Programme" returns to the index; the selector switches programme in place.
    Effect::new(move |_| {
        let id = selected.get();
        let tab = tab.get();
        // Skip the write when the URL already means this state: the mount normalisation and the
        // back button both land here, and a redundant navigate would retrigger the read effect.
        let current = query.get_untracked();
        let current_id = current.get("programme").unwrap_or_default();
        let current_tab = programme_tab(&current.get("tab").unwrap_or_default());
        if current_id == id && current_tab == tab {
            return;
        }
        let target = if id.is_empty() {
            "/programme".to_owned()
        } else {
            format!("/programme?programme={id}&tab={tab}")
        };
        navigate(
            &target,
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });
    let open = Callback::new(move |id: String| {
        selected.set(id);
        tab.set("overview".to_owned());
    });
    view! {
        {move || {
            let rows = programmes.get_value();
            let all_projects = projects.get_value();
            let id = selected.get();
            match rows.iter().find(|programme| programme.id == id).cloned() {
                Some(programme) => {
                    let projects = all_projects
                        .into_iter()
                        .filter(|project| {
                            project.programme_id.as_deref() == Some(programme.id.as_str())
                        })
                        .collect::<Vec<_>>();
                    view! {
                        <ProgrammeWorkspace
                            programme=programme
                            programmes=rows.clone()
                            projects=projects
                            tab=tab
                            selected=selected
                        />
                    }.into_any()
                }
                None => programme_index(rows, all_projects, open).into_any(),
            }
        }}
    }
}

/// The programme index: every programme with its measured project count, opened by its row.
fn programme_index(
    programmes: Vec<ProgrammeOut>,
    projects: Vec<ProjectOut>,
    open: Callback<String>,
) -> AnyView {
    if programmes.is_empty() {
        return view! { <Empty message="No programmes in this tenant yet.".to_owned()/> }
            .into_any();
    }
    let rows = programmes
        .into_iter()
        .map(|programme| {
            let count = projects
                .iter()
                .filter(|project| project.programme_id.as_deref() == Some(programme.id.as_str()))
                .count();
            let owner = programme
                .owner_user_id
                .clone()
                .unwrap_or_else(|| "—".to_owned());
            let id = programme.id.clone();
            let click = move |_| open.run(id.clone());
            view! {
                <tr>
                    <td>
                        <button
                            class="btn small"
                            data-testid="programme-open"
                            data-programme=programme.id.clone()
                            on:click=click
                        >
                            {programme.name.clone()}
                        </button>
                    </td>
                    <td><StatusPill status=programme.status.clone()/></td>
                    <td class="num">{fmt_int(count as i64)}</td>
                    <td class="mono">{owner}</td>
                    <td class="num">{programme.version.to_string()}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="page" data-ds="studio" data-testid="programme-index">
            <p class="muted">
                "Every programme in the tenant. Open one for its workspace: overview, tranches, benefits, stakeholders, outputs and registers."
            </p>
            <table class="table">
                <thead>
                    <tr>
                        <th>"Programme"</th><th>"Status"</th><th>"Projects"</th>
                        <th>"Owner"</th><th>"Version"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }.into_any()
}

#[component]
fn ProgrammeWorkspace(
    programme: ProgrammeOut,
    programmes: Vec<ProgrammeOut>,
    projects: Vec<ProjectOut>,
    tab: RwSignal<String>,
    selected: RwSignal<String>,
) -> impl IntoView {
    let programme_id = programme.id.clone();
    let owner = programme
        .owner_user_id
        .clone()
        .unwrap_or_else(|| "—".to_owned());
    let subtitle = format!(
        "{} · owner {} · v{}",
        programme.status, owner, programme.version
    );
    let project_count = projects.len();
    let chips = vec![("Projects".to_owned(), fmt_int(project_count as i64))];
    let links = vec![(
        "Open in Outputs ↗".to_owned(),
        format!("/outputs?programme={programme_id}"),
    )];
    let path = vec![
        ("Portfolio".to_owned(), "/portfolio".to_owned()),
        ("Programme".to_owned(), "/programme".to_owned()),
    ];
    let options = programmes
        .into_iter()
        .map(|programme| (programme.id, programme.name))
        .collect::<Vec<_>>();
    let switch = move |event| {
        selected.set(select_value(&event));
        tab.set("overview".to_owned());
    };
    let tranches_id = programme_id.clone();
    let benefits_id = programme_id.clone();
    let stakeholders_id = programme_id.clone();
    let outputs_id = programme_id.clone();
    let registers_id = programme_id.clone();
    let overview_projects = projects.clone();
    let register_projects = projects;
    view! {
        <div class="page" data-ds="studio" data-testid="programme-workspace">
            <ScopeHeader
                path=path
                title=programme.name.clone()
                subtitle=subtitle
                chips=chips
                links=links
            />
            <label class="field">
                <span>"Programme"</span>
                <select prop:value=move || selected.get() on:change=switch>
                    {options
                        .into_iter()
                        .map(|(id, name)| view! {
                            <option value=id.clone()>{name}</option>
                        })
                        .collect_view()}
                </select>
            </label>
            <nav class="tabs" aria-label="Programme tabs">
                {PROGRAMME_TABS
                    .into_iter()
                    .map(|(key, label)| {
                        let active = move || tab.get() == key;
                        view! {
                            <button
                                type="button"
                                class="tab"
                                class:selected=active
                                data-testid=format!("programme-tab-{key}")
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
            {move || match tab.get().as_str() {
                "scope" => view! { <CapabilityScopeTab/> }.into_any(),
                "tranches" => view! {
                    <ProgrammeTranches programme_id=tranches_id.clone()/>
                }.into_any(),
                "benefits" => view! {
                    <ProgrammeBenefits programme_id=benefits_id.clone()/>
                }.into_any(),
                "stakeholders" => view! {
                    <ProgrammeStakeholders programme_id=stakeholders_id.clone()/>
                }.into_any(),
                "outputs" => view! {
                    <ProgrammeDeliverables programme_id=outputs_id.clone()/>
                }.into_any(),
                "registers" => view! {
                    <ProgrammeRegisters programme_id=registers_id.clone() projects=register_projects.clone()/>
                }.into_any(),
                _ => view! {
                    <ProgrammeOverview programme_id=programme_id.clone() projects=overview_projects.clone()/>
                }.into_any(),
            }}
        </div>
    }
}

// ── overview ───────────────────────────────────────────────────────────────────────────────

/// The overview's reads: the programme metrics, the pending gates of its projects, and the
/// definition set of its definition-set project.
#[derive(Clone, Debug, Default)]
struct ProgrammeOverviewData {
    /// `metrics.programme`'s output, when the action is in this role's manifest.
    metrics: Option<Value>,
    /// Pending approvals for the programme's projects; `None` when the action is absent.
    approvals: Option<Vec<Value>>,
    /// The definition-set project's documents; `None` when the read is absent or has no project,
    /// with the reason in [`Self::definition_note`].
    definition: Option<Vec<Value>>,
    definition_note: Option<String>,
}

async fn load_overview(
    ctx: AppCtx,
    programme_id: String,
    project_ids: Vec<String>,
    definition_project: Option<String>,
) -> Result<ProgrammeOverviewData, ApiError> {
    let client = ctx.client();
    let mut out = ProgrammeOverviewData::default();
    if ctx.has_action("metrics.programme") {
        let invocation = client
            .invoke(
                "metrics.programme",
                json!({ "programme_id": programme_id }),
                InvokeOptions::default(),
            )
            .await?;
        out.metrics = Some(invocation.output);
    }
    if ctx.has_action("approvals.list") {
        let invocation = client
            .invoke(
                "approvals.list",
                json!({ "status": "pending", "limit": 200 }),
                InvokeOptions::default(),
            )
            .await?;
        let rows = rows_of(&invocation.output)
            .into_iter()
            .filter(|row| {
                row.get("project_id")
                    .and_then(Value::as_str)
                    .map(|id| project_ids.iter().any(|own| own == id))
                    .unwrap_or(false)
            })
            .collect::<Vec<_>>();
        out.approvals = Some(rows);
    }
    if ctx.has_action("documents.list") {
        match definition_project {
            Some(project) => {
                let invocation = client
                    .invoke(
                        "documents.list",
                        json!({ "project_id": project, "limit": 100 }),
                        InvokeOptions::default(),
                    )
                    .await?;
                out.definition = Some(rows_of(&invocation.output));
            }
            None => {
                out.definition_note = Some(
                    "No definition-set project (key P0) is recorded for this programme, so no definition artefact is listed."
                        .to_owned(),
                );
            }
        }
    } else {
        out.definition_note = Some(
            "documents.list is not in this role's manifest, so the definition set is unavailable to your role."
                .to_owned(),
        );
    }
    Ok(out)
}

#[component]
fn ProgrammeOverview(programme_id: String, projects: Vec<ProjectOut>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let project_ids = projects
        .iter()
        .map(|project| project.id.clone())
        .collect::<Vec<_>>();
    let definition_project = projects
        .iter()
        .find(|project| project.key == "P0")
        .map(|project| project.id.clone());
    let resource = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme_id = programme_id.clone();
        let project_ids = project_ids.clone();
        let definition_project = definition_project.clone();
        async move { load_overview(ctx, programme_id, project_ids, definition_project).await }
    });
    let retry = Callback::new(move |_| resource.refetch());
    let projects_view = projects;
    view! {
        {move || match resource.get() {
            None => view! { <p class="muted">"Reading the programme…"</p> }.into_any(),
            Some(Err(error)) => {
                view! { <ErrorPanel error=error on_retry=retry/> }.into_any()
            }
            Some(Ok(data)) => {
                let metrics_view = match data.metrics.clone() {
                    None => view! {
                        <p class="muted" role="note">
                            "metrics.programme is not in this role's manifest, so the programme metrics are unavailable to your role."
                        </p>
                    }.into_any(),
                    Some(metrics) => view! {
                        <div class="metrics" data-testid="programme-metrics">
                            <Tile
                                label="Benefits".to_owned()
                                value=format!("{}/{}", scalar(&metrics, "realised"), scalar(&metrics, "planned"))
                                detail="realised / planned profiles".to_owned()
                            />
                            <Tile
                                label="Benefit ratio".to_owned()
                                value=scalar(&metrics, "benefit_ratio")
                                detail="realised / planned; never authored".to_owned()
                            />
                            <Tile
                                label="Risks overdue".to_owned()
                                value=scalar(&metrics, "risks_overdue")
                                detail="open rows past their review".to_owned()
                            />
                            <Tile
                                label="Tranches".to_owned()
                                value=list_len(&metrics, "tranches").to_string()
                                detail="from metrics.programme".to_owned()
                            />
                            <Tile
                                label="Gates".to_owned()
                                value=list_len(&metrics, "gates").to_string()
                                detail="approvals in the window".to_owned()
                            />
                            <Tile
                                label="Never refused".to_owned()
                                value=list_len(&metrics, "never_refused").to_string()
                                detail="decided gates with no rejection".to_owned()
                            />
                        </div>
                    }.into_any(),
                };
                let projects_rows = projects_view
                    .iter()
                    .map(|project| view! {
                        <tr>
                            <td class="mono">{project.key.clone()}</td>
                            <td><strong>{project.name.clone()}</strong></td>
                            <td><StatusPill status=project.status.clone()/></td>
                            <td>{project.project_type_code.clone().unwrap_or_else(|| "—".to_owned())}</td>
                            <td>{project.phase_code.clone().unwrap_or_else(|| "—".to_owned())}</td>
                        </tr>
                    })
                    .collect_view();
                let approvals_view = match data.approvals.clone() {
                    None => view! {
                        <p class="muted" role="note">
                            "approvals.list is not in this role's manifest, so the pending gates are unavailable to your role."
                        </p>
                    }.into_any(),
                    Some(rows) if rows.is_empty() => view! {
                        <Empty message="No gate is pending for this programme's projects.".to_owned()/>
                    }.into_any(),
                    Some(rows) => {
                        let body = rows
                            .into_iter()
                            .map(|row| {
                                let project = row
                                    .get("project_id")
                                    .and_then(Value::as_str)
                                    .and_then(|id| {
                                        projects_view
                                            .iter()
                                            .find(|project| project.id == id)
                                            .map(|project| project.name.clone())
                                    })
                                    .unwrap_or_else(|| "—".to_owned());
                                view! {
                                    <tr data-testid="programme-approval-row">
                                        <td><strong>{dash(&row, "gate")}</strong></td>
                                        <td>{dash(&row, "kind")}</td>
                                        <td><small>{project}</small></td>
                                        <td><span class="badge amber">{dash(&row, "status")}</span></td>
                                    </tr>
                                }
                            })
                            .collect_view();
                        view! {
                            <table class="table" data-testid="programme-approvals">
                                <thead>
                                    <tr><th>"Gate"</th><th>"Kind"</th><th>"Project"</th><th>"Status"</th></tr>
                                </thead>
                                <tbody>{body}</tbody>
                            </table>
                        }.into_any()
                    }
                };
                let definition_view = match data.definition.clone() {
                    None => view! {
                        <p class="muted" role="note">
                            {data.definition_note.clone().unwrap_or_else(|| "No definition set.".to_owned())}
                        </p>
                    }.into_any(),
                    Some(rows) if rows.is_empty() => view! {
                        <Empty message="The definition-set project holds no document yet.".to_owned()/>
                    }.into_any(),
                    Some(rows) => {
                        let body = rows
                            .into_iter()
                            .map(|row| view! {
                                <tr data-testid="programme-definition-row">
                                    <td><strong>{dash(&row, "title")}</strong></td>
                                    <td>{dash(&row, "category")}</td>
                                    <td>{publishable_label(&row)}</td>
                                    <td class="num">{version_of(&row).unwrap_or(0).to_string()}</td>
                                </tr>
                            })
                            .collect_view();
                        view! {
                            <table class="table" data-testid="programme-definition">
                                <thead>
                                    <tr><th>"Artefact"</th><th>"Category"</th><th>"Publishable"</th><th>"Version"</th></tr>
                                </thead>
                                <tbody>{body}</tbody>
                            </table>
                        }.into_any()
                    }
                };
                view! {
                    <div class="grid two">
                        <section class="panel" data-testid="programme-health">
                            <div class="panel-head"><h2>"Programme health"</h2></div>
                            <div class="panel-body">{metrics_view}</div>
                        </section>
                        <section class="panel" data-testid="programme-projects">
                            <div class="panel-head">
                                <h2>"Projects"</h2>
                                <span class="badge">{fmt_int(projects_view.len() as i64)}</span>
                            </div>
                            <div class="panel-body">
                                {if projects_view.is_empty() {
                                    view! {
                                        <Empty message="No project rolls up to this programme yet.".to_owned()/>
                                    }.into_any()
                                } else {
                                    view! {
                                        <table class="table" data-testid="programme-project-table">
                                            <thead>
                                                <tr><th>"Key"</th><th>"Project"</th><th>"Status"</th><th>"Type"</th><th>"Phase"</th></tr>
                                            </thead>
                                            <tbody>{projects_rows}</tbody>
                                        </table>
                                    }.into_any()
                                }}
                            </div>
                        </section>
                    </div>
                    <div class="grid two">
                        <section class="panel" data-testid="programme-pending-gates">
                            <div class="panel-head"><h2>"Pending gates"</h2></div>
                            <div class="panel-body">{approvals_view}</div>
                        </section>
                        <section class="panel" data-testid="programme-definition-set">
                            <div class="panel-head"><h2>"Definition set"</h2></div>
                            <div class="panel-body">{definition_view}</div>
                        </section>
                    </div>
                }.into_any()
            }
        }}
    }
}

// ── tranches and reviews ───────────────────────────────────────────────────────────────────

#[component]
fn ProgrammeTranches(programme_id: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let has = move || ctx.has_action("tranches.list");
    let read_id = programme_id.clone();
    let tranches = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme_id = read_id.clone();
        async move { load_programme_read(ctx, "tranches.list", programme_id).await }
    });
    let review_id = programme_id.clone();
    let reviews = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme_id = review_id.clone();
        async move { load_programme_read(ctx, "tranches.review_list", programme_id).await }
    });
    let retry_tranches = Callback::new(move |_| tranches.refetch());
    let retry_reviews = Callback::new(move |_| reviews.refetch());
    let record = RwSignal::new(None::<RecordSel>);
    let sheet = RwSignal::new(None::<SheetOpen>);
    let refresh_all = Callback::new(move |_| {
        tranches.refetch();
        reviews.refetch();
    });
    let create_for = StoredValue::new(programme_id.clone());
    view! {
        {move || if !has() {
            view! {
                <p class="muted" role="note">
                    "tranches.list is not in this role's manifest, so the tranches are unavailable to your role."
                </p>
            }.into_any()
        } else {
            view! {
                <section class="panel">
                    <div class="panel-head">
                        <h2>"Tranches"</h2>
                        {move || {
                            let programme_id = create_for.get_value();
                            ctx.has_action("tranches.create").then(|| {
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
                            })
                        }}
                    </div>
                    <div class="panel-body">
                        {move || match tranches.get() {
                            None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_tranches/> }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <Empty message="No tranches on this programme yet.".to_owned()/>
                            }.into_any(),
                            Some(Ok(rows)) => view! {
                                <table class="table" data-testid="programme-tranches">
                                    <thead>
                                        <tr>
                                            <th>"Number"</th><th>"State"</th><th>"Entry"</th><th>"Exit"</th>
                                            <th>"Review at"</th><th>"Baseline"</th><th>"Version"</th><th></th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|row| {
                                            let sel = RecordSel {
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
                                            let open = sel.clone();
                                            view! {
                                                <tr>
                                                    <td class="mono">{int(&row, "number").to_string()}</td>
                                                    <td><StatusPill status=dash(&row, "state")/></td>
                                                    <td class="num">{criteria_count(&row, "entry_criteria")}</td>
                                                    <td class="num">{criteria_count(&row, "exit_criteria")}</td>
                                                    <td>{dash(&row, "review_at")}</td>
                                                    <td class="mono">{dash(&row, "baseline_ref")}</td>
                                                    <td class="num">{version_of(&row).unwrap_or(0).to_string()}</td>
                                                    <td>
                                                        <button
                                                            class="btn small"
                                                            data-testid="open-tranche"
                                                            on:click=move |_| record.set(Some(open.clone()))
                                                        >"Open"</button>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any(),
                        }}
                        {move || record.get().map(|sel| {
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
                                        <button class="btn small" on:click=move |_| record.set(None)>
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
                    </div>
                </section>
                <section class="panel">
                    <div class="panel-head"><h2>"Tranche reviews"</h2></div>
                    <div class="panel-body">
                        {move || if !ctx.has_action("tranches.review_list") {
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
                    </div>
                </section>
                {move || sheet.get().map(|open| view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                            <ActionSheet
                                action=open.action.clone()
                                binding=open.binding.clone()
                                on_refresh=Some(refresh_all)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                })}
            }.into_any()
        }}
    }
}

// ── benefits ───────────────────────────────────────────────────────────────────────────────

#[component]
fn ProgrammeBenefits(programme_id: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let id = programme_id.clone();
    let benefits = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme_id = id.clone();
        async move { load_benefits(ctx, programme_id).await }
    });
    let map_id = programme_id.clone();
    let links = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme_id = map_id.clone();
        async move { load_programme_read(ctx, "benefits.link_list", programme_id).await }
    });
    let transition_id = programme_id.clone();
    let transitions = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme_id = transition_id.clone();
        async move { load_programme_read(ctx, "benefits.transition_list", programme_id).await }
    });
    let measure_id = programme_id.clone();
    let measurements = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme_id = measure_id.clone();
        async move { load_programme_read(ctx, "benefits.measurement_list", programme_id).await }
    });
    let retry_benefits = Callback::new(move |_| benefits.refetch());
    let retry_links = Callback::new(move |_| links.refetch());
    let retry_transitions = Callback::new(move |_| transitions.refetch());
    let retry_measurements = Callback::new(move |_| measurements.refetch());
    let sheet = RwSignal::new(None::<SheetOpen>);
    let refresh_all = Callback::new(move |_| {
        benefits.refetch();
        links.refetch();
        transitions.refetch();
        measurements.refetch();
    });
    let link_for = StoredValue::new(programme_id.clone());
    view! {
        <section class="panel">
            <div class="panel-head"><h2>"Benefits and their accountable seats"</h2></div>
            <div class="panel-body">
                {move || if !ctx.has_action("benefits.list") {
                    view! {
                        <p class="muted" role="note">
                            "benefits.list is not in this role's manifest, so the benefits are unavailable to your role."
                        </p>
                    }.into_any()
                } else {
                    match benefits.get() {
                        None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_benefits/> }.into_any(),
                        Some(Ok(rows)) if rows.is_empty() => view! {
                            <Empty message="No benefits on this programme yet.".to_owned()/>
                        }.into_any(),
                        Some(Ok(rows)) => view! {
                            <table class="table" data-testid="programme-benefits">
                                <thead>
                                    <tr>
                                        <th>"Reference"</th><th>"Outcome"</th><th>"Target"</th>
                                        <th>"Accountable seat"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows.into_iter().map(|(benefit, seat)| view! {
                                        <tr>
                                            <td>{text(&benefit, "reference")}</td>
                                            <td>{text(&benefit, "observable_outcome")}</td>
                                            <td class="num">{num_dash(&benefit, "target")}</td>
                                            <td>{seat}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any(),
                    }
                }}
            </div>
        </section>
        <section class="panel">
            <div class="panel-head">
                <h2>"Benefits map"</h2>
                {move || {
                    let programme_id = link_for.get_value();
                    ctx.has_action("benefits.link").then(|| {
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
                    })
                }}
            </div>
            <div class="panel-body">
                {move || if !ctx.has_action("benefits.link_list") {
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
            </div>
        </section>
        <section class="panel">
            <div class="panel-head">
                <h2>"Transitions and realisation"</h2>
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
            <div class="panel-body">
                {move || if !ctx.has_action("benefits.transition_list") {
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
            </div>
        </section>
        <section class="panel">
            <div class="panel-head">
                <h2>"Measurements"</h2>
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
            <div class="panel-body">
                {move || if !ctx.has_action("benefits.measurement_list") {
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
            </div>
        </section>
        {move || sheet.get().map(|open| view! {
            <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                    <ActionSheet
                        action=open.action.clone()
                        binding=open.binding.clone()
                        on_refresh=Some(refresh_all)
                        on_close=Callback::new(move |_| sheet.set(None))
                    />
                </div>
            </div>
        })}
    }
}

// ── stakeholders ───────────────────────────────────────────────────────────────────────────

#[component]
fn ProgrammeStakeholders(programme_id: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let read_id = programme_id.clone();
    let profiles = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme_id = read_id.clone();
        async move { load_programme_read(ctx, "stakeholders.profile_list", programme_id).await }
    });
    let retry = Callback::new(move |_| profiles.refetch());
    let record = RwSignal::new(None::<RecordSel>);
    let sheet = RwSignal::new(None::<SheetOpen>);
    let refresh_all = Callback::new(move |_| profiles.refetch());
    let create_for = StoredValue::new(programme_id);
    view! {
        <section class="panel">
            <div class="panel-head">
                <h2>"Stakeholder profiles"</h2>
                {move || {
                    let programme_id = create_for.get_value();
                    ctx.has_action("stakeholders.profile_create").then(|| {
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
                    })
                }}
            </div>
            <div class="panel-body">
                {move || if !ctx.has_action("stakeholders.profile_list") {
                    view! {
                        <p class="muted" role="note">
                            "stakeholders.profile_list is not in this role's manifest, so the profiles are unavailable to your role."
                        </p>
                    }.into_any()
                } else {
                    match profiles.get() {
                        None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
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
                                        let sel = RecordSel {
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
                                        let open = sel.clone();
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
                                                        on:click=move |_| record.set(Some(open.clone()))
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
                {move || record.get().map(|sel| {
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
                                <button class="btn small" on:click=move |_| record.set(None)>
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
            </div>
        </section>
        {move || sheet.get().map(|open| view! {
            <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                    <ActionSheet
                        action=open.action.clone()
                        binding=open.binding.clone()
                        on_refresh=Some(refresh_all)
                        on_close=Callback::new(move |_| sheet.set(None))
                    />
                </div>
            </div>
        })}
    }
}

// ── registers ─────────────────────────────────────────────────────────────────────────────

/// The six register kinds a project and a programme carry.
const REGISTER_KINDS: [&str; 6] = [
    "risk",
    "issue",
    "assumption",
    "dependency",
    "benefit",
    "change",
];

/// The programme's RAID rows: its own programme-level register plus each of its projects'
/// registers, read concurrently and bounded by the project count.
async fn load_registers(
    ctx: AppCtx,
    programme_id: String,
    project_ids: Vec<String>,
) -> Result<Vec<Value>, ApiError> {
    let client = ctx.client();
    let mut rows = read_rows(
        &client,
        "registers.list",
        json!({ "programme_id": programme_id }),
    )
    .await?;
    let reads = project_ids.into_iter().map(|id| {
        let client = client.clone();
        async move {
            read_rows(&client, "registers.list", json!({ "project_id": id }))
                .await
                .unwrap_or_default()
        }
    });
    for batch in futures_util::future::join_all(reads).await {
        rows.extend(batch);
    }
    Ok(rows)
}

#[component]
fn ProgrammeRegisters(programme_id: String, projects: Vec<ProjectOut>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let has = move || ctx.has_action("registers.list");
    let project_ids = projects
        .iter()
        .map(|project| project.id.clone())
        .collect::<Vec<_>>();
    let resource = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let programme_id = programme_id.clone();
        let project_ids = project_ids.clone();
        async move {
            if !ctx.has_action("registers.list") {
                return Ok(Vec::new());
            }
            load_registers(ctx, programme_id, project_ids).await
        }
    });
    let retry = Callback::new(move |_| resource.refetch());
    let projects_view = projects;
    view! {
        {move || if !has() {
            view! {
                <p class="muted" role="note">
                    "registers.list is not in this role's manifest, so the registers are unavailable to your role."
                </p>
            }.into_any()
        } else {
            match resource.get() {
                None => view! { <p class="muted">"Reading the registers…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(rows)) => {
                    let total = rows.len();
                    let groups = REGISTER_KINDS
                        .into_iter()
                        .map(|kind| {
                            let mut matched = rows
                                .iter()
                                .filter(|row| text(row, "kind") == kind)
                                .cloned()
                                .collect::<Vec<_>>();
                            matched.sort_by(|left, right| {
                                text(left, "code").cmp(&text(right, "code"))
                            });
                            view! {
                                <section class="panel" data-testid=format!("programme-register-{kind}")>
                                    <div class="panel-head">
                                        <h2>{format!("{kind}s")}</h2>
                                        <span class="badge">{matched.len()}</span>
                                    </div>
                                    <div class="panel-body">
                                        {if matched.is_empty() {
                                            view! {
                                                <Empty message=format!("No {kind} is recorded for this programme.")/>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <table class="table" data-testid="programme-register-table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Code"</th><th>"Title"</th><th>"Scope"</th>
                                                            <th>"Severity"</th><th>"Status"</th><th>"Owner job"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {matched.into_iter().map(|row| {
                                                            let scope = row
                                                                .get("project_id")
                                                                .and_then(Value::as_str)
                                                                .and_then(|id| {
                                                                    projects_view
                                                                        .iter()
                                                                        .find(|project| project.id == id)
                                                                        .map(|project| project.key.clone())
                                                                })
                                                                .unwrap_or_else(|| "programme".to_owned());
                                                            view! {
                                                                <tr data-testid="programme-register-row">
                                                                    <td class="mono">{dash(&row, "code")}</td>
                                                                    <td><strong>{dash(&row, "title")}</strong></td>
                                                                    <td><small>{scope}</small></td>
                                                                    <td>{dash(&row, "severity")}</td>
                                                                    <td><StatusPill status=dash(&row, "status")/></td>
                                                                    <td class="mono">{dash(&row, "owner_job_id")}</td>
                                                                </tr>
                                                            }
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            }.into_any()
                                        }}
                                    </div>
                                </section>
                            }
                        })
                        .collect_view();
                    view! {
                        <div data-testid="programme-registers">
                            <p class="muted">
                                {format!("{total} register row(s) across the programme and its projects, grouped by kind.")}
                            </p>
                            {groups}
                        </div>
                    }.into_any()
                }
            }
        }}
    }
}

// ── small value helpers ───────────────────────────────────────────────────────────────────

/// A page's rows, whether the action wraps them in `items` or returns a bare array.
fn rows_of(value: &Value) -> Vec<Value> {
    match value.get("items").and_then(Value::as_array) {
        Some(items) => items.clone(),
        None => value.as_array().cloned().unwrap_or_default(),
    }
}

/// A scalar cell: a number, a string or a boolean; `—` for null and absence.
fn scalar(value: &Value, key: &str) -> String {
    match value.get(key) {
        Some(Value::Number(number)) => number.to_string(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Bool(flag)) => flag.to_string(),
        _ => "—".to_owned(),
    }
}

fn list_len(value: &Value, key: &str) -> usize {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0)
}

/// A tranche criterion count: an array's length, `—` when absent, one for a scalar.
fn criteria_count(row: &Value, key: &str) -> String {
    match row.get(key) {
        Some(Value::Array(items)) => items.len().to_string(),
        Some(Value::Null) | None => "—".to_owned(),
        Some(_) => "1".to_owned(),
    }
}

fn publishable_label(row: &Value) -> String {
    match row.get("publishable").and_then(Value::as_bool) {
        Some(true) => "publishable".to_owned(),
        Some(false) => "not publishable".to_owned(),
        None => "—".to_owned(),
    }
}
