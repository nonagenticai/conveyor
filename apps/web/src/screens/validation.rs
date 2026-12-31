//! Validation — the measured programme: every project's status and its recorded evidence, read
//! from the tenant's own rows, alongside the served coverage record (`docs/design/data/coverage.json`,
//! served at `/design/data/coverage.json`).
//!
//! The coverage record reaches the Validation screen's coverage model: Programme, Screens and
//! Actions tabs; project coverage gaps and `blocked_by`; evidence; and the audit of actions the
//! app shell invokes. An absent coverage record names
//! itself rather than rendering an empty page, and the tenant's own project table stays live.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_navigate, use_query_map};
use serde_json::{Value, json};

use crate::api::{ApiError, Client};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, fmt_int};
use crate::screens::v2_data::{get_all_pages, read_all_rows, text};
use crate::state::AppCtx;

const COVERAGE_PATH: &str = "/design/data/coverage.json";
const COVERAGE_SOURCE: &str = "docs/design/data/coverage.json";

/// The three validation tabs (Programme, Screens, Actions), plus the published build-control
/// snapshot tab.
const VALIDATION_TABS: [(&str, &str); 4] = [
    ("programme", "Programme"),
    ("screens", "Screens"),
    ("actions", "Actions"),
    ("control", "Control"),
];

/// Normalise the `tab=` facet; an unknown value opens the Programme view.
fn validation_tab(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "screens" => "screens".to_owned(),
        "actions" => "actions".to_owned(),
        "control" => "control".to_owned(),
        _ => "programme".to_owned(),
    }
}

#[derive(Clone, Debug, Default)]
struct ValidationData {
    projects: Vec<Value>,
    programmes: Vec<Value>,
    coverage: Option<Value>,
}

/// The served coverage record. An absent or unreadable record is a named state on the page, not
/// an error panel: the tenant's own measured projects still render.
async fn load_coverage(client: &Client) -> Option<Value> {
    match client.get(COVERAGE_PATH).await {
        Ok(value) if value.is_object() => Some(value),
        _ => None,
    }
}

async fn load(ctx: AppCtx) -> Result<ValidationData, ApiError> {
    let client = ctx.client();
    let projects = get_all_pages(&client, "/api/projects?limit=200").await?;
    let programmes = if ctx.has_action("programmes.list") {
        read_all_rows(&client, "programmes.list", json!({ "limit": 50 })).await?
    } else {
        Vec::new()
    };
    let coverage = load_coverage(&client).await;
    Ok(ValidationData {
        projects,
        programmes,
        coverage,
    })
}

fn meta_text(row: &Value, key: &str) -> String {
    row.get("meta")
        .and_then(|meta| meta.get(key))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| "—".to_owned())
}

/// A coverage field as display text: an empty or absent string is `—`.
fn value_text(row: &Value, key: &str) -> String {
    match row.get(key).and_then(Value::as_str) {
        Some(value) if !value.trim().is_empty() => value.to_owned(),
        _ => "—".to_owned(),
    }
}

/// A list field as display text, joined for a table cell.
fn list_text(row: &Value, key: &str) -> String {
    let values: Vec<String> = row
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| match item {
                    Value::String(value) if !value.trim().is_empty() => Some(value.clone()),
                    Value::String(_) | Value::Null => None,
                    other => Some(other.to_string()),
                })
                .collect()
        })
        .unwrap_or_default();
    if values.is_empty() {
        "—".to_owned()
    } else {
        values.join(", ")
    }
}

fn nested_int(row: &Value, keys: &[&str]) -> i64 {
    let mut current = row;
    for key in keys {
        match current.get(*key) {
            Some(next) => current = next,
            None => return 0,
        }
    }
    current.as_i64().unwrap_or(0)
}

fn measured_pair(row: &Value, key: &str) -> String {
    let pair = row
        .get("measured")
        .and_then(|measured| measured.get(key))
        .and_then(Value::as_array);
    match pair {
        Some(values) if values.len() >= 2 => {
            let have = values.first().and_then(Value::as_i64).unwrap_or(0);
            let declared = values.get(1).and_then(Value::as_i64).unwrap_or(0);
            format!("{have}/{declared}")
        }
        _ => "—".to_owned(),
    }
}

fn measured_text(row: &Value) -> String {
    format!(
        "{} · {} · {}",
        measured_pair(row, "tables"),
        measured_pair(row, "actions"),
        measured_pair(row, "modules")
    )
}

fn units_text(row: &Value) -> String {
    let Some(units) = row.get("units") else {
        return "—".to_owned();
    };
    let open = units.get("open").and_then(Value::as_i64).unwrap_or(0);
    let claimed = units.get("claimed").and_then(Value::as_i64).unwrap_or(0);
    let blocked = units.get("blocked").and_then(Value::as_i64).unwrap_or(0);
    let mut out = format!("{open} open");
    if claimed > 0 {
        out.push_str(&format!(" · {claimed} claimed"));
    }
    if blocked > 0 {
        out.push_str(&format!(" · {blocked} blocked"));
    }
    out
}

fn status_tone(status: &str) -> &'static str {
    match status {
        "built" | "live" | "standing" => "ok",
        "partial" | "mixed" => "wait",
        _ => "muted",
    }
}

fn tranche_key(row: &Value) -> (i64, String) {
    match row.get("tranche") {
        Some(Value::Number(number)) => (number.as_i64().unwrap_or(i64::MAX), number.to_string()),
        Some(Value::String(value)) => (value.parse::<i64>().unwrap_or(i64::MAX), value.clone()),
        _ => (i64::MAX, "—".to_owned()),
    }
}

fn tranche_groups(projects: &[Value]) -> Vec<(String, Vec<Value>)> {
    let mut keys: Vec<(i64, String)> = Vec::new();
    for row in projects {
        let key = tranche_key(row);
        if !keys.iter().any(|existing| existing.1 == key.1) {
            keys.push(key);
        }
    }
    keys.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
    keys.into_iter()
        .map(|(_, key)| {
            let rows = projects
                .iter()
                .filter(|row| tranche_key(row).1 == key)
                .cloned()
                .collect::<Vec<_>>();
            (key, rows)
        })
        .collect()
}

#[component]
pub fn ValidationScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let navigate = use_navigate();
    let initial = query.get_untracked();
    let tab = RwSignal::new(validation_tab(&initial.get("tab").unwrap_or_default()));
    // The URL is the state in both directions: an external change (back button, deep link) sets
    // the signal, and the effect below mirrors a tab click back into the URL facet.
    Effect::new(move |_| {
        let query = query.get();
        let requested = validation_tab(&query.get("tab").unwrap_or_default());
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
    });
    Effect::new(move |_| {
        let current_tab = tab.get();
        let query = query.get_untracked();
        let current = validation_tab(&query.get("tab").unwrap_or_default());
        if current == current_tab {
            return;
        }
        let target = format!("/validation?tab={current_tab}");
        navigate(
            &target,
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="validation-title">
            <header class="screen-head">
                <div>
                    <h1 id="validation-title">"Validation"</h1>
                    <p class="muted">
                        "The programme measured against its own plans — projects, coverage gaps, screens and the actions invoked by the pack, from the served coverage record and the tenant's own rows."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <nav
                class="tabs"
                role="tablist"
                aria-label="Validation tabs"
                data-testid="validation-tabs"
            >
                {VALIDATION_TABS
                    .into_iter()
                    .map(|(key, label)| view! {
                        <button
                            type="button"
                            class="tab"
                            role="tab"
                            class:selected=move || tab.get() == key
                            aria-selected=move || (tab.get() == key).to_string()
                            data-testid=format!("validation-tab-{key}")
                            on:click=move |_| tab.set(key.to_owned())
                        >
                            {label}
                        </button>
                    })
                    .collect_view()}
            </nav>
            {move || {
                let tab_key = tab.get();
                if tab_key == "control" {
                    return view! { <crate::screens::pack::ControlTab/> }.into_any();
                }
                match data.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <ErrorPanel error=error on_retry=retry/>
                    }
                    .into_any(),
                    Some(Ok(data)) => view! {
                        <ValidationBody data=data tab=tab_key/>
                    }
                    .into_any(),
                }
            }}
        </section>
    }
}

#[component]
fn ValidationBody(data: ValidationData, tab: String) -> impl IntoView {
    let coverage_screens = data.coverage.clone();
    let coverage_actions = data.coverage.clone();
    match tab.as_str() {
        "screens" => view! { <CoverageScreens coverage=coverage_screens/> }.into_any(),
        "actions" => view! { <CoverageActions coverage=coverage_actions/> }.into_any(),
        _ => view! {
            <ProgrammeTab
                projects=data.projects
                programmes=data.programmes
                coverage=data.coverage
            />
        }
        .into_any(),
    }
}

#[component]
fn ProgrammeTab(
    projects: Vec<Value>,
    programmes: Vec<Value>,
    coverage: Option<Value>,
) -> impl IntoView {
    let active = projects
        .iter()
        .filter(|row| text(row, "status") == "active")
        .count();
    let closed = projects
        .iter()
        .filter(|row| text(row, "status") == "closed")
        .count();
    let programme_name = {
        let programmes = programmes.clone();
        move |id: &str| -> String {
            programmes
                .iter()
                .find(|row| text(row, "id") == id)
                .map(|row| text(row, "name"))
                .unwrap_or_else(|| "—".to_owned())
        }
    };

    view! {
        <CoverageProgramme coverage=coverage/>
        <h2>"Tenant projects"</h2>
        <div class="grid-3">
            <Tile label="Projects".to_owned() value=fmt_int(projects.len() as i64) detail="tenant rows".to_owned()/>
            <Tile label="Active".to_owned() value=fmt_int(active as i64) detail="in flight".to_owned()/>
            <Tile label="Completed".to_owned() value=fmt_int(closed as i64) detail="recorded closure".to_owned()/>
        </div>
        <div class="grid-3">
            <Tile label="Programmes".to_owned() value=fmt_int(programmes.len() as i64) detail="tenant rows".to_owned()/>
        </div>
        {if projects.is_empty() {
            view! { <Empty message="No project in this tenant yet.".to_owned()/> }.into_any()
        } else {
            let programme_name = programme_name.clone();
            view! {
                <table class="table" data-testid="validation-table">
                    <thead><tr><th>"Key"</th><th>"Project"</th><th>"Status"</th><th>"Phase"</th><th>"Evidence"</th><th>"Programme"</th></tr></thead>
                    <tbody>
                        {projects.into_iter().map(|row| {
                            let programme_id = text(&row, "programme_id");
                            let programme = if programme_id == "—" { "—".to_owned() } else { programme_name(&programme_id) };
                            view! {
                                <tr>
                                    <td class="mono">{text(&row, "key")}</td>
                                    <td>{text(&row, "name")}</td>
                                    <td><StatusPill status=text(&row, "status")/></td>
                                    <td>{meta_text(&row, "phase")}</td>
                                    <td class="mono">{meta_text(&row, "evidence")}</td>
                                    <td>{programme}</td>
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
fn CoverageAbsent() -> impl IntoView {
    view! {
        <div class="panel callout bad" role="note" data-testid="validation-coverage-absent">
            <div class="hd">"Coverage record absent"</div>
            <p>
                <strong>"No coverage data is loaded."</strong>
                " The served record "
                <span class="mono">{COVERAGE_SOURCE}</span>
                " is absent from "
                <span class="mono">{COVERAGE_PATH}</span>
                ". Run "
                <span class="mono">"python3 scripts/build-coverage.py"</span>
                " to build it."
            </p>
        </div>
    }
}

#[component]
fn CoverageProgramme(coverage: Option<Value>) -> impl IntoView {
    let Some(coverage) = coverage else {
        return view! { <CoverageAbsent/> }.into_any();
    };
    let summary = coverage.get("summary").cloned().unwrap_or(Value::Null);
    let project_summary = summary.get("projects").cloned().unwrap_or(Value::Null);
    let _screen_summary = summary.get("screens").cloned().unwrap_or(Value::Null);
    let project_total = nested_int(&summary, &["projects", "total"]);
    let built = nested_int(&summary, &["projects", "by_status", "built"]);
    let partial = nested_int(&summary, &["projects", "by_status", "partial"]);
    let proposed = nested_int(&summary, &["projects", "by_status", "proposed"]);
    let uncovered = project_summary
        .get("uncovered")
        .and_then(Value::as_array)
        .map(|items| items.len() as i64)
        .unwrap_or(0);
    let screens_total = nested_int(&summary, &["screens", "total"]);
    let live = nested_int(&summary, &["screens", "by_status", "live"]);
    let mixed = nested_int(&summary, &["screens", "by_status", "mixed"]);
    let proposed_screens = nested_int(&summary, &["screens", "by_status", "proposed"]);
    let legacy = nested_int(&summary, &["screens", "by_status", "legacy"]);
    let projects = coverage
        .get("projects")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let groups = tranche_groups(&projects);
    let no_projects = groups.is_empty();

    view! {
        <div data-testid="validation-coverage-programme">
            <div class="grid-2">
                <section class="panel">
                    <div class="ph"><span>"Programme"</span></div>
                    <dl class="kv">
                        <dt>"Projects"</dt><dd>{fmt_int(project_total)}</dd>
                        <dt>"Built"</dt><dd>{fmt_int(built)}</dd>
                        <dt>"Partial"</dt><dd>{fmt_int(partial)}</dd>
                        <dt>"Proposed (V2)"</dt><dd>{fmt_int(proposed)}</dd>
                        <dt>"Uncovered"</dt><dd>{fmt_int(uncovered)}</dd>
                    </dl>
                    <p class="muted">
                        "A project is built when every artefact its plan declares exists; partial when some do; proposed when its V2 slice has no code. A non-built project with no open unit fails the gate."
                    </p>
                </section>
                <section class="panel">
                    <div class="ph"><span>"Surfaces"</span></div>
                    <dl class="kv">
                        <dt>"Screens"</dt><dd>{fmt_int(screens_total)}</dd>
                        <dt>"Live"</dt><dd>{fmt_int(live)}</dd>
                        <dt>"Mixed"</dt><dd>{fmt_int(mixed)}</dd>
                        <dt>"Proposed"</dt><dd>{fmt_int(proposed_screens)}</dd>
                        <dt>"Legacy V1"</dt><dd>{fmt_int(legacy)}</dd>
                    </dl>
                    <p class="muted">
                        "A live screen reads or writes the platform; mixed means part of the page is real; proposed is a V2 destination with no backend call; legacy is a retained V1 surface."
                    </p>
                </section>
            </div>
            {if no_projects {
                view! {
                    <Empty message="No project coverage row in the served record.".to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <div>
                        {groups
                            .into_iter()
                            .map(|(tranche, rows)| {
                                let count = rows.len();
                                let built_count = rows
                                    .iter()
                                    .filter(|row| text(row, "status") == "built")
                                    .count();
                                let heading = format!(
                                    "Tranche {tranche} · {count} project{}",
                                    if count == 1 { "" } else { "s" }
                                );
                                let badge = format!("{built_count} built");
                                let testid = format!("validation-coverage-tranche-{tranche}");
                                view! {
                                    <section class="panel" data-testid=testid style="margin-top:12px">
                                        <div class="ph">
                                            <span>{heading}</span>
                                            <span>{badge}</span>
                                        </div>
                                        <div class="tablewrap">
                                            <table class="table">
                                                <thead>
                                                    <tr>
                                                        <th>"Project"</th>
                                                        <th>"Track"</th>
                                                        <th>"Status"</th>
                                                        <th>"Measured t/a/m"</th>
                                                        <th>"Units"</th>
                                                        <th>"Blocked by"</th>
                                                        <th>"Gap"</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {rows
                                                        .into_iter()
                                                        .map(|row| {
                                                            let key = text(&row, "key");
                                                            let name = value_text(&row, "name");
                                                            let track = value_text(&row, "track");
                                                            let status = value_text(&row, "status");
                                                            let tone = status_tone(&status);
                                                            let measured = measured_text(&row);
                                                            let units = units_text(&row);
                                                            let blocked = list_text(&row, "blocked_by");
                                                            let gap = value_text(&row, "gap");
                                                            view! {
                                                                <tr>
                                                                    <td>
                                                                        <strong>{key}</strong>
                                                                        <small>{format!(" · {name}")}</small>
                                                                    </td>
                                                                    <td>{track}</td>
                                                                    <td>
                                                                        <span class=format!("pill {tone}")>{status}</span>
                                                                    </td>
                                                                    <td class="mono">{measured}</td>
                                                                    <td>{units}</td>
                                                                    <td>{blocked}</td>
                                                                    <td><small>{gap}</small></td>
                                                                </tr>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </tbody>
                                            </table>
                                        </div>
                                    </section>
                                }
                            })
                            .collect_view()}
                    </div>
                }
                .into_any()
            }}
        </div>
    }
    .into_any()
}

#[component]
fn CoverageScreens(coverage: Option<Value>) -> impl IntoView {
    let Some(coverage) = coverage else {
        return view! { <CoverageAbsent/> }.into_any();
    };
    let screens = coverage
        .get("screens")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    view! {
        <section class="panel" data-testid="validation-coverage-screens">
            <div class="ph"><span>"Surfaces"</span></div>
            {if screens.is_empty() {
                view! {
                    <Empty message="No screen coverage row in the served record.".to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Screen"</th>
                                    <th>"Status"</th>
                                    <th>"Evidence"</th>
                                    <th>"Gap"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {screens
                                    .into_iter()
                                    .map(|row| {
                                        let title = value_text(&row, "title");
                                        let key = value_text(&row, "key");
                                        let status = value_text(&row, "status");
                                        let tone = status_tone(&status);
                                        let evidence = list_text(&row, "evidence");
                                        let gap = value_text(&row, "gap");
                                        view! {
                                            <tr>
                                                <td>
                                                    <strong>{title}</strong>
                                                    <small>{format!(" · {key}")}</small>
                                                </td>
                                                <td>
                                                    <span class=format!("pill {tone}")>{status}</span>
                                                </td>
                                                <td><small class="mono">{evidence}</small></td>
                                                <td><small>{gap}</small></td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
            <p class="muted">
                "Every row resolves in the pack; a missing page or an unknown status fails check-coverage.cjs."
            </p>
        </section>
    }
    .into_any()
}

#[component]
fn CoverageActions(coverage: Option<Value>) -> impl IntoView {
    let Some(coverage) = coverage else {
        return view! { <CoverageAbsent/> }.into_any();
    };
    let actions = coverage
        .get("actions_invoked")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    view! {
        <section class="panel" data-testid="validation-coverage-actions">
            <div class="ph"><span>"Actions invoked by the pack"</span></div>
            {if actions.is_empty() {
                view! {
                    <Empty message="No action is invoked by the design pack.".to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Action"</th>
                                    <th>"Invoked at"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {actions
                                    .into_iter()
                                    .map(|row| {
                                        let name = value_text(&row, "name");
                                        let line = row
                                            .get("line")
                                            .and_then(Value::as_i64)
                                            .map(|line| {
                                                let file = row
                                                    .get("file")
                                                    .and_then(Value::as_str)
                                                    .unwrap_or("apps/web/src/app.rs");
                                                format!("{file}:{line}")
                                            })
                                            .unwrap_or_else(|| "—".to_owned());
                                        view! {
                                            <tr>
                                                <td class="mono">{name}</td>
                                                <td><small>{line}</small></td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
            <p class="muted">
                "Every name resolves in the compiled registry dump docs/design/data/actions.json."
            </p>
        </section>
    }
    .into_any()
}
