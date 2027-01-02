//! Issue backlog — the live issue registry read through `GET /api/issues`, joined to the
//! tenant's projects and development units (SPEC_V2 §10.5; T18 #3179).
//!
//! The screen reads the live registry endpoint only; the committed pack is never presented as
//! live data. When the endpoint answers `issue-registry-not-loaded` the screen shows a neutral
//! notice, never an error or a zero count; an older stored copy is named stale.

use leptos::prelude::*;
use leptos_router::components::A;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, StatusPill};
use crate::models::ProjectOut;
use crate::screens::v2_data::{rows, text};
use crate::state::AppCtx;

/// `owner/name#N` names the issue a development unit carries; the number is the join key.
fn unit_issue_number(issue_ref: &str) -> Option<u64> {
    issue_ref.rsplit_once('#')?.1.parse::<u64>().ok()
}

#[component]
pub fn IssuesScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0u32);
    let selected_issue = RwSignal::new(Option::<u64>::None);
    let selected_unit = RwSignal::new(Option::<String>::None);

    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            let registry = match client.get("/api/issues").await {
                Ok(value) => (value, false),
                Err(error) if error.is_issue_registry_not_loaded() => (Value::Null, true),
                Err(error) => return Err(error),
            };
            let (registry, not_loaded) = registry;
            if not_loaded {
                return Ok::<(Value, Vec<ProjectOut>, Vec<Value>, bool), ApiError>((
                    Value::Null,
                    Vec::new(),
                    Vec::new(),
                    true,
                ));
            }
            let projects: Vec<ProjectOut> = serde_json::from_value::<Page<ProjectOut>>(
                client.get("/api/projects?limit=200").await?,
            )
            .map_err(|error| ApiError::schema("projects", error.to_string()))?
            .items;
            let units = if ctx.has_action("development_projects.list") {
                let invocation = client
                    .invoke(
                        "development_projects.list",
                        json!({"limit": 500}),
                        InvokeOptions::default(),
                    )
                    .await?;
                rows(&invocation.output)
            } else {
                Vec::new()
            };
            Ok::<(Value, Vec<ProjectOut>, Vec<Value>, bool), ApiError>((
                registry, projects, units, false,
            ))
        }
    });

    let unit_detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let unit_id = selected_unit.get();
        let client = ctx.client();
        async move {
            let Some(unit_id) = unit_id else {
                return Ok::<Option<Value>, ApiError>(None);
            };
            if !ctx.has_action("development_projects.get") {
                return Ok(None);
            }
            let invocation = client
                .invoke(
                    "development_projects.get",
                    json!({ "development_project_id": unit_id }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok(Some(invocation.output))
        }
    });

    let retry = Callback::new(move |_| {
        refresh.update(|count| *count += 1);
        data.refetch();
    });

    view! {
        <section class="screen" aria-labelledby="issues-title">
            <header class="screen-head">
                <div>
                    <h1 id="issues-title">"Issue backlog"</h1>
                    <p class="muted">
                        "The live GitHub issue registry, joined to the tenant's projects and development units."
                    </p>
                </div>
                <button class="btn" on:click=move |_| refresh.update(|count| *count += 1)>"Refresh"</button>
            </header>
            {move || match data.get() {
                None => view! { <p class="muted">"Reading the issue registry…"</p> }.into_any(),
                Some(Err(error)) => view! {
                    <ErrorPanel error=error on_retry=retry/>
                }.into_any(),
                Some(Ok((registry, projects, units, not_loaded))) => {
                    if not_loaded {
                        return view! {
                            <p class="notice" role="status" data-testid="issues-not-loaded">
                                "The issue list is not loaded yet. It will appear here once the first load has finished."
                            </p>
                        }.into_any();
                    }
                    let issues: Vec<Value> = registry
                        .get("issues")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let stale = registry
                        .get("stale")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let provenance_source = registry
                        .get("provenance")
                        .and_then(|value| value.get("source"))
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                        .to_owned();
                    let age_seconds = registry
                        .get("age_seconds")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    // An error/unconfigured payload answered as JSON (or a partial sweep with
                    // missing pages) still renders the heading and a clear human message below.
                    let registry_error = registry
                        .get("error")
                        .and_then(Value::as_str)
                        .or_else(|| registry.get("detail").and_then(Value::as_str))
                        .or_else(|| registry.get("type").and_then(Value::as_str))
                        .map(str::to_owned);
                    let partial = registry
                        .get("partial")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let missing: Vec<String> = registry
                        .get("missing")
                        .and_then(Value::as_array)
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(Value::as_str)
                                .map(str::to_owned)
                                .collect()
                        })
                        .unwrap_or_default();
                    let partial_view = partial.then(|| {
                        let detail = if missing.is_empty() {
                            "some GitHub pages could not be fetched".to_owned()
                        } else {
                            format!("pages: {}", missing.join(", "))
                        };
                        view! {
                            <p class="notice" role="alert" data-testid="issues-partial">
                                {format!("Partial registry: {detail}.")}
                            </p>
                        }
                    });
                    let provenance = if stale {
                        view! {
                            <p class="notice" role="status" data-testid="issues-provenance">
                                {format!(
                                    "Stale: the last good registry copy ({provenance_source}) is being served while a fresh list is loaded (age {age_seconds}s)."
                                )}
                            </p>
                        }.into_any()
                    } else {
                        view! {
                            <p class="muted" role="status" data-testid="issues-provenance">
                                {format!("Live registry: {provenance_source} (age {age_seconds}s).")}
                            </p>
                        }.into_any()
                    };
                    let selected = selected_issue.get();
                    let table_view = if issues.is_empty() {
                        let message = match &registry_error {
                            Some(error) => format!(
                                "The issue registry has no data to show: {error}. Check the tenant's registered repository and sealed credential, then retry."
                            ),
                            None => "No issue is reported by the live registry.".to_owned(),
                        };
                        view! {
                            <div data-testid="issues-empty">
                                <Empty message=message/>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <table class="table" data-testid="issues-table">
                                <thead>
                                    <tr>
                                        <th>"#"</th>
                                        <th>"Title"</th>
                                        <th>"State"</th>
                                        <th>"Project"</th>
                                        <th>"Development unit"</th>
                                        <th>""</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {issues.iter().map(|issue| {
                                        let number = issue
                                            .get("number")
                                            .and_then(Value::as_u64)
                                            .unwrap_or(0);
                                        let title = text(issue, "title");
                                        let state = text(issue, "state");
                                        let project_name = projects
                                            .iter()
                                            .find(|project| {
                                                project
                                                    .meta
                                                    .get("issues")
                                                    .and_then(Value::as_array)
                                                    .map(|items| {
                                                        items.iter().any(|item| {
                                                            item.as_u64() == Some(number)
                                                        })
                                                    })
                                                    .unwrap_or(false)
                                            })
                                            .map(|project| format!("{} · {}", project.key, project.name))
                                            .unwrap_or_else(|| "—".to_owned());
                                        let linked_unit = units.iter().find(|unit| {
                                            unit_issue_number(&text(unit, "issue_ref"))
                                                == Some(number)
                                        });
                                        let unit_text = linked_unit
                                            .map(|unit| {
                                                format!(
                                                    "{} · {}",
                                                    text(unit, "project_key"),
                                                    text(unit, "status")
                                                )
                                            })
                                            .unwrap_or_else(|| "—".to_owned());
                                        let unit_id = linked_unit.and_then(|unit| {
                                            unit.get("id")
                                                .and_then(Value::as_str)
                                                .map(str::to_owned)
                                        });
                                        let selected_row = selected == Some(number);
                                        let open_number = number;
                                        view! {
                                            <tr
                                                data-testid="issues-row"
                                                data-number=number.to_string()
                                                class:selected=selected_row
                                            >
                                                <td class="mono">{format!("#{number}")}</td>
                                                <td>{title}</td>
                                                <td><StatusPill status=state/></td>
                                                <td>{project_name}</td>
                                                <td>{unit_text}</td>
                                                <td>
                                                    <button
                                                        type="button"
                                                        class="btn small"
                                                        data-testid="issue-open"
                                                        on:click=move |_| {
                                                            selected_issue.set(Some(open_number));
                                                            selected_unit.set(unit_id.clone());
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
                    };
                    let detail_view = match selected {
                        None => view! {
                            <p class="muted" data-testid="issue-detail-empty">
                                "Select an issue to see its project and development unit."
                            </p>
                        }.into_any(),
                        Some(number) => {
                            match issues
                                .iter()
                                .find(|issue| issue.get("number").and_then(Value::as_u64) == Some(number))
                            {
                                None => view! {
                                    <p class="muted" data-testid="issue-detail-empty">
                                        "The selected issue is not in this registry response."
                                    </p>
                                }.into_any(),
                                Some(issue) => {
                                    let title = text(issue, "title");
                                    let state = text(issue, "state");
                                    let url = text(issue, "url");
                                    let labels = issue
                                        .get("labels")
                                        .and_then(Value::as_array)
                                        .map(|items| {
                                            items
                                                .iter()
                                                .filter_map(|label| label.get("name").and_then(Value::as_str))
                                                .collect::<Vec<_>>()
                                                .join(", ")
                                        })
                                        .unwrap_or_default();
                                    let project = projects.iter().find(|project| {
                                        project
                                            .meta
                                            .get("issues")
                                            .and_then(Value::as_array)
                                            .map(|items| {
                                                items.iter().any(|item| item.as_u64() == Some(number))
                                            })
                                            .unwrap_or(false)
                                    });
                                    let project_view = match project {
                                        None => view! {
                                            <p class="muted" data-testid="issue-project">"No project claims this issue."</p>
                                        }.into_any(),
                                        Some(project) => view! {
                                            <p data-testid="issue-project">
                                                "Project: "
                                                <A href=format!("/projects/{}", project.id)>
                                                    {format!("{} · {}", project.key, project.name)}
                                                </A>
                                            </p>
                                        }.into_any(),
                                    };
                                    let linked_unit = units.iter().find(|unit| {
                                        unit_issue_number(&text(unit, "issue_ref")) == Some(number)
                                    });
                                    let unit_view = match linked_unit {
                                        None => view! {
                                            <div data-testid="issue-linked-unit">
                                                <Empty message="This issue is not linked to a development unit.".to_owned()/>
                                            </div>
                                        }.into_any(),
                                        Some(unit) => {
                                            let unit_id = text(unit, "id");
                                            let unit_link_id = unit_id.clone();
                                            let state_detail = unit_detail.get();
                                            let detail_lines = match state_detail {
                                                None => view! {
                                                    <p class="muted">"Reading the linked development unit…"</p>
                                                }.into_any(),
                                                Some(Err(error)) => view! {
                                                    <p class="notice" role="alert">
                                                        {format!("development_projects.get refused: {error}")}
                                                    </p>
                                                }.into_any(),
                                                Some(Ok(None)) => view! {
                                                    <p class="muted">"development_projects.get is not in this role's manifest."</p>
                                                }.into_any(),
                                                Some(Ok(Some(record))) => {
                                                    let recorded_steps: Vec<String> = record
                                                        .get("steps")
                                                        .and_then(Value::as_array)
                                                        .map(|steps| {
                                                            steps
                                                                .iter()
                                                                .filter_map(|step| {
                                                                    step.get("step")
                                                                        .and_then(Value::as_str)
                                                                        .map(str::to_owned)
                                                                })
                                                                .collect()
                                                        })
                                                        .unwrap_or_default();
                                                    let gates: Vec<String> = record
                                                        .get("gates")
                                                        .and_then(Value::as_array)
                                                        .map(|gates| {
                                                            gates
                                                                .iter()
                                                                .filter_map(|gate| {
                                                                    let name = gate
                                                                        .get("gate")
                                                                        .and_then(Value::as_str)?;
                                                                    let status = gate
                                                                        .get("status")
                                                                        .and_then(Value::as_str)
                                                                        .unwrap_or("pending");
                                                                    Some(format!("{name}: {status}"))
                                                                })
                                                                .collect()
                                                        })
                                                        .unwrap_or_default();
                                                    view! {
                                                        <dl class="kv" data-testid="issue-linked-unit-state">
                                                            <dt>"Status"</dt>
                                                            <dd>{text(&record, "status")}</dd>
                                                            <dt>"Lane"</dt>
                                                            <dd class="mono">{text(&record, "lane")}</dd>
                                                            <dt>"Repository"</dt>
                                                            <dd class="mono">{text(&record, "repo")}</dd>
                                                            <dt>"Recorded steps"</dt>
                                                            <dd>{if recorded_steps.is_empty() { "none".to_owned() } else { recorded_steps.join(", ") }}</dd>
                                                            <dt>"Gates"</dt>
                                                            <dd>{if gates.is_empty() { "none open".to_owned() } else { gates.join("; ") }}</dd>
                                                        </dl>
                                                    }.into_any()
                                                }
                                            };
                                            view! {
                                                <div data-testid="issue-linked-unit" data-unit=unit_id.clone()>
                                                    <h3>"Linked development unit"</h3>
                                                    <p>
                                                        <strong>{text(unit, "project_key")}</strong>
                                                        " · "
                                                        <StatusPill status=text(unit, "status")/>
                                                    </p>
                                                    <p class="mono muted">
                                                        {format!("lane {} · latest step {}", text(unit, "lane"), text(unit, "latest_step"))}
                                                    </p>
                                                    <p>
                                                        <A href=format!("/development?unit={unit_link_id}")>
                                                            "Open in Development ↗"
                                                        </A>
                                                    </p>
                                                    {detail_lines}
                                                </div>
                                            }.into_any()
                                        }
                                    };
                                    view! {
                                        <section class="panel" data-testid="issue-detail" data-number=number.to_string()>
                                            <h2>{format!("#{number} {title}")}</h2>
                                            <p>
                                                <StatusPill status=state/>
                                                " "
                                                {(!labels.is_empty()).then(move || view! {
                                                    <span class="muted">{format!("labels: {labels}")}</span>
                                                })}
                                            </p>
                                            {(!url.is_empty() && url != "—").then(move || view! {
                                                <p><a href=url target="_blank" rel="noreferrer">"Open on GitHub ↗"</a></p>
                                            })}
                                            {project_view}
                                            {unit_view}
                                        </section>
                                    }.into_any()
                                }
                            }
                        }
                    };
                    view! {
                        {provenance}
                        {partial_view}
                        {table_view}
                        {detail_view}
                    }.into_any()
                }
            }}
        </section>
    }
}
