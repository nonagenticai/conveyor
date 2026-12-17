//! Risks — the served risk dashboard (#2965 P2).
//!
//! `risks.dashboard` answers one scope (exactly one of `programme_id` / `project_id`): totals,
//! 5×5 inherent and residual heatmaps, the overdue review queue and the risk rows with their
//! mitigation progress. The screen also drives the mitigation loop over the existing
//! `registers.create` / `registers.update` actions and the plan/board work-package actions
//! (`cards.create` → `wbs.create` → `registers.update` links.cards). Every write is a governed
//! action whose refusal is shown verbatim; no number is computed on the client that the served
//! dashboard did not return.

use std::collections::BTreeMap;

use chrono::{Duration, Utc};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use serde_json::{Map, Value, json};

use crate::api::{ApiError, Invocation, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, fmt_int, short_id};
use crate::models::{ProgrammeOut, ProjectOut};
use crate::screens::v2::load_projects;
use crate::state::AppCtx;

/// Invoke one action and keep the server's machine code beside its sentence, naming the action
/// that refused so an error state or form notice never hides which boundary answered.
async fn invoke_verbatim(
    ctx: AppCtx,
    name: &str,
    input: Value,
    if_match: Option<i64>,
) -> Result<Invocation, String> {
    let client = ctx.client();
    match client
        .invoke_problem(
            name,
            input,
            InvokeOptions {
                if_match,
                ..InvokeOptions::default()
            },
        )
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
            Err(format!("{name} refused: {text}"))
        }
    }
}

fn opt_i64(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_u64().and_then(|number| i64::try_from(number).ok()))
        .or_else(|| value.as_f64().map(|number| number.round() as i64))
        .or_else(|| {
            value
                .as_str()
                .and_then(|text| text.trim().parse::<i64>().ok())
        })
}

fn value_i64(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(opt_i64)
}

fn axis_number(value: &Value) -> Option<i64> {
    opt_i64(value)
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn dash(value: &Value, key: &str) -> String {
    let found = text(value, key);
    if found.is_empty() {
        "—".to_owned()
    } else {
        found
    }
}

fn count_text(value: &Value, key: &str) -> String {
    value_i64(value, key)
        .map(fmt_int)
        .unwrap_or_else(|| "—".to_owned())
}

fn owner_label(row: &Value) -> String {
    let owner = text(row, "owner");
    if !owner.is_empty() {
        return owner;
    }
    let job = text(row, "owner_job_id");
    if job.is_empty() {
        "—".to_owned()
    } else {
        short_id(Some(job.as_str()))
    }
}

fn mitigation_progress(row: &Value) -> String {
    let work_packages = row.get("mitigation_work_packages");
    let done = work_packages.and_then(|value| value_i64(value, "done"));
    let total = work_packages.and_then(|value| value_i64(value, "total"));
    match (done, total) {
        (Some(done), Some(total)) => format!("{done}/{total}"),
        _ => "—".to_owned(),
    }
}

fn residual_score(row: &Value) -> Option<i64> {
    if let Some(score) = value_i64(row, "residual_score") {
        return Some(score);
    }
    if let Some(score) = row
        .get("residual")
        .and_then(|value| value_i64(value, "score"))
    {
        return Some(score);
    }
    let probability = row.get("residual_probability").and_then(axis_number)?;
    let impact = row.get("residual_impact").and_then(axis_number)?;
    Some(probability * impact)
}

fn default_review_date() -> String {
    (Utc::now().date_naive() + Duration::days(30)).to_string()
}

fn scope_choice(
    mode: &str,
    programme_id: &str,
    project_id: &str,
) -> Option<(&'static str, String)> {
    if mode == "project" {
        let id = project_id.trim();
        (!id.is_empty()).then(|| ("project_id", id.to_owned()))
    } else {
        let id = programme_id.trim();
        (!id.is_empty()).then(|| ("programme_id", id.to_owned()))
    }
}

fn risk_project_id(row: &Value, selected_project: &str) -> String {
    let from_row = text(row, "project_id");
    if !from_row.is_empty() {
        from_row
    } else {
        selected_project.trim().to_owned()
    }
}

fn append_card(links: Option<&Value>, card_id: &str) -> Value {
    let mut map = Map::new();
    for key in ["cards", "requirements", "decisions"] {
        let items = links
            .and_then(|value| value.get(key))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        map.insert(key.to_owned(), Value::Array(items));
    }
    if let Some(items) = map.get_mut("cards").and_then(Value::as_array_mut) {
        let already_linked = items.iter().any(|item| {
            item.as_str() == Some(card_id)
                || item.get("id").and_then(Value::as_str) == Some(card_id)
        });
        if !already_linked {
            items.push(Value::String(card_id.to_owned()));
        }
    }
    Value::Object(map)
}

fn status_options(current: &str) -> Vec<String> {
    let current = current.trim();
    let mut options = Vec::new();
    if current.is_empty() {
        options.push(String::new());
    } else if !["open", "mitigated", "accepted", "closed", "cancelled"].contains(&current) {
        options.push(current.to_owned());
    }
    for option in ["open", "mitigated", "accepted", "closed", "cancelled"] {
        options.push(option.to_owned());
    }
    options
}

fn response_category_options(current: &str) -> Vec<String> {
    let current = current.trim();
    let mut options = Vec::new();
    if current.is_empty() {
        options.push(String::new());
    }
    for option in [
        "avoid", "reduce", "transfer", "accept", "exploit", "enhance", "share",
    ] {
        options.push(option.to_owned());
    }
    if !current.is_empty()
        && ![
            "avoid", "reduce", "transfer", "accept", "exploit", "enhance", "share",
        ]
        .contains(&current)
    {
        options.insert(0, current.to_owned());
    }
    options
}

fn option_label(value: &str) -> String {
    if value.is_empty() {
        "unchanged".to_owned()
    } else {
        value.replace('_', " ")
    }
}

fn impact_options() -> Vec<String> {
    let mut options = vec![String::new()];
    for value in 1..=5 {
        options.push(value.to_string());
    }
    options
}

#[derive(Clone, Debug, Default)]
struct ScopeOptions {
    programmes: Vec<ProgrammeOut>,
    projects: Vec<ProjectOut>,
}

async fn load_scope_options(ctx: AppCtx) -> Result<ScopeOptions, ApiError> {
    let client = ctx.client();
    let projects = load_projects(&client).await?;
    let mut programmes = Vec::new();
    if ctx.has_action("programmes.list") {
        if let Ok(invocation) = client
            .invoke(
                "programmes.list",
                json!({ "limit": 200 }),
                InvokeOptions::default(),
            )
            .await
            && let Ok(page) = serde_json::from_value::<Page<ProgrammeOut>>(invocation.output)
        {
            programmes = page.items;
        }
    }
    Ok(ScopeOptions {
        programmes,
        projects,
    })
}

async fn create_mitigation_work_package(
    ctx: AppCtx,
    project_id: &str,
    risk_id: &str,
    risk_version: Option<i64>,
    links: Option<&Value>,
    title: &str,
    body: &str,
    risk_reduction: i64,
) -> Result<String, String> {
    let client = ctx.client();
    let project = client
        .get(&format!("/api/projects/{project_id}"))
        .await
        .map_err(|error| format!("project read refused: {error}"))?;
    let board_id = project
        .get("boards")
        .and_then(Value::as_array)
        .and_then(|boards| boards.first())
        .and_then(|board| board.get("id"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "the project has no board to create a mitigation card on".to_owned())?;
    let board = invoke_verbatim(ctx, "boards.get", json!({ "id": board_id }), None)
        .await?
        .output;
    let lists = board
        .get("lists")
        .and_then(Value::as_array)
        .ok_or_else(|| "boards.get returned no lanes".to_owned())?;
    let list_id = lists
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .or_else(|| {
            lists
                .iter()
                .find(|row| row["list"]["kind"] != "archive" && row["list"]["kind"] != "done")
        })
        .and_then(|row| row["list"]["id"].as_str())
        .map(str::to_owned)
        .ok_or_else(|| "the project's board has no live lane for a mitigation card".to_owned())?;
    let card_types = invoke_verbatim(ctx, "card_types.list", json!({}), None)
        .await?
        .output;
    let items = card_types
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| "card_types.list returned no items".to_owned())?;
    let card_type_code = items
        .iter()
        .find(|row| row["code"] == "feature")
        .or_else(|| items.first())
        .and_then(|row| row["code"].as_str())
        .map(str::to_owned)
        .ok_or_else(|| "the tenant has no active card type for a mitigation card".to_owned())?;
    let mut card_input = json!({
        "board_id": board_id,
        "list_id": list_id,
        "name": title,
        "card_type_code": card_type_code,
    });
    if !body.is_empty() {
        card_input["description"] = json!(body);
    }
    let created = invoke_verbatim(ctx, "cards.create", card_input, None).await?;
    let card_id = created
        .output
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "cards.create returned no card id".to_owned())?;
    let mut wbs_input = json!({
        "project_id": project_id,
        "kind": "work_package",
        "title": title,
        "card_id": card_id,
        "risk_reduction": risk_reduction,
    });
    if !body.is_empty() {
        wbs_input["body"] = json!(body);
    }
    invoke_verbatim(ctx, "wbs.create", wbs_input, None).await?;
    let links = append_card(links, &card_id);
    invoke_verbatim(
        ctx,
        "registers.update",
        json!({ "id": risk_id, "links": links }),
        risk_version,
    )
    .await?;
    Ok(card_id)
}

#[component]
fn HeatmapPanel(title: String, testid: String, cells: Vec<Value>) -> impl IntoView {
    let mut counts = BTreeMap::<(i64, i64), i64>::new();
    for cell in &cells {
        let probability = cell.get("probability").and_then(axis_number);
        let impact = cell.get("impact").and_then(axis_number);
        let count = cell.get("count").and_then(opt_i64).unwrap_or(0);
        if let (Some(probability), Some(impact)) = (probability, impact)
            && (1..=5).contains(&probability)
            && (1..=5).contains(&impact)
        {
            *counts.entry((probability, impact)).or_insert(0) += count;
        }
    }
    let rows = [5i64, 4, 3, 2, 1]
        .into_iter()
        .map(|probability| {
            let cells = [1i64, 2, 3, 4, 5]
                .into_iter()
                .map(|impact| {
                    let count = counts.get(&(probability, impact)).copied().unwrap_or(0);
                    let label =
                        format!("Probability {probability}, impact {impact}: {count} risk(s)");
                    view! {
                        <td
                            data-testid="heatmap-cell"
                            data-probability=probability.to_string()
                            data-impact=impact.to_string()
                            aria-label=label.clone()
                            title=label
                        >
                            {count.to_string()}
                        </td>
                    }
                })
                .collect_view();
            view! {
                <tr>
                    <th scope="row">{format!("Probability {probability}")}</th>
                    {cells}
                </tr>
            }
        })
        .collect_view();
    let headers = [1i64, 2, 3, 4, 5]
        .into_iter()
        .map(|impact| {
            view! {
                <th scope="col" aria-label=format!("Impact {impact}")>
                    {format!("Impact {impact}")}
                </th>
            }
        })
        .collect_view();
    view! {
        <section class="panel" data-testid=testid>
            <div class="panel-head"><h2>{title.clone()}</h2></div>
            <div class="panel-body">
                <table class="table" aria-label=title>
                    <thead>
                        <tr>
                            <th scope="col">"Probability / Impact"</th>
                            {headers}
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </section>
    }
}

#[component]
pub fn RisksScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let initial = query.get_untracked();
    let initial_project = initial.get("project").unwrap_or_default();
    let initial_programme = initial.get("programme").unwrap_or_default();
    let mode = RwSignal::new(if initial_project.trim().is_empty() {
        "programme".to_owned()
    } else {
        "project".to_owned()
    });
    let programme_id = RwSignal::new(initial_programme);
    let project_id = RwSignal::new(initial_project);
    let refresh = RwSignal::new(0u32);
    let notice = RwSignal::new(Option::<String>::None);

    let options = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        async move { load_scope_options(ctx).await }
    });
    let retry_options = Callback::new(move |_| options.refetch());

    // With no scope chosen the first programme (or, for a tenant without programmes, the first
    // project) is the snapshot's own default; an explicit query selection is never overwritten.
    Effect::new(move |_| {
        let Some(Ok(loaded)) = options.get() else {
            return;
        };
        if mode.get_untracked() == "programme" && programme_id.get_untracked().trim().is_empty() {
            if let Some(first) = loaded.programmes.first() {
                programme_id.set(first.id.clone());
            } else if let Some(first) = loaded.projects.first() {
                mode.set("project".to_owned());
                project_id.set(first.id.clone());
            }
        } else if mode.get_untracked() == "project"
            && project_id.get_untracked().trim().is_empty()
            && let Some(first) = loaded.projects.first()
        {
            project_id.set(first.id.clone());
        }
    });

    let dashboard = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let mode = mode.get();
        let programme = programme_id.get();
        let project = project_id.get();
        let granted = ctx.has_action("risks.dashboard");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            let Some((key, id)) = scope_choice(&mode, &programme, &project) else {
                return Ok(Value::Null);
            };
            let mut input = Map::new();
            input.insert(key.to_owned(), Value::String(id));
            invoke_verbatim(ctx, "risks.dashboard", Value::Object(input), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    // ── create form ──────────────────────────────────────────────────────────────────────────
    let create_open = RwSignal::new(false);
    let create_code = RwSignal::new(String::new());
    let create_title = RwSignal::new(String::new());
    let create_probability = RwSignal::new(String::new());
    let create_impact = RwSignal::new("3".to_owned());
    let create_owner_job = RwSignal::new(String::new());
    let create_owner_role = RwSignal::new(String::new());
    let create_review_at = RwSignal::new(default_review_date());
    let minimum_review_date = Utc::now().date_naive().to_string();
    let create_link_kind = RwSignal::new("card".to_owned());
    let create_link_ref = RwSignal::new(String::new());
    let create_error = RwSignal::new(Option::<String>::None);

    let submit_create = Callback::new(move |_: ()| {
        let mode_value = mode.get_untracked();
        let Some((key, scope_id)) = scope_choice(
            &mode_value,
            &programme_id.get_untracked(),
            &project_id.get_untracked(),
        ) else {
            create_error.set(Some(
                "Choose a programme or project before creating a risk.".to_owned(),
            ));
            return;
        };
        let code = create_code.get_untracked().trim().to_owned();
        let title = create_title.get_untracked().trim().to_owned();
        let probability = create_probability.get_untracked().trim().to_owned();
        let impact = create_impact
            .get_untracked()
            .trim()
            .parse::<i32>()
            .unwrap_or(0);
        let owner_job = create_owner_job.get_untracked().trim().to_owned();
        let owner_role = create_owner_role.get_untracked().trim().to_owned();
        let review_at = create_review_at.get_untracked().trim().to_owned();
        let link_kind = create_link_kind.get_untracked();
        let link_ref = create_link_ref.get_untracked().trim().to_owned();
        if code.is_empty() || title.is_empty() || probability.is_empty() {
            create_error.set(Some("code, title and probability are required.".to_owned()));
            return;
        }
        if !(1..=5).contains(&impact) {
            create_error.set(Some("impact must be between 1 and 5.".to_owned()));
            return;
        }
        if owner_job.is_empty() && owner_role.is_empty() {
            create_error.set(Some(
                "An owner (job id or owner role) is required.".to_owned(),
            ));
            return;
        }
        let today = Utc::now().date_naive().to_string();
        if review_at.is_empty() || review_at <= today {
            create_error.set(Some("review_at must be a future date.".to_owned()));
            return;
        }
        if link_ref.is_empty() {
            create_error.set(Some(
                "A minimal link (card id or reference) is required.".to_owned(),
            ));
            return;
        }
        create_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            let mut input = json!({
                "kind": "risk",
                "code": code,
                "title": title,
                "probability": probability,
                "impact": impact,
                "review_at": review_at,
                "links": { "cards": [], "requirements": [], "decisions": [] },
            });
            input[key] = json!(scope_id);
            if !owner_job.is_empty() {
                input["owner_job_id"] = json!(owner_job);
            }
            if !owner_role.is_empty() {
                input["meta"] = json!({ "owner": owner_role });
            }
            match link_kind.as_str() {
                "requirement" => input["links"]["requirements"] = json!([{ "ref": link_ref }]),
                "decision" => input["links"]["decisions"] = json!([{ "ref": link_ref }]),
                _ => input["links"]["cards"] = json!([link_ref]),
            }
            match invoke_verbatim(ctx, "registers.create", input, None).await {
                Ok(_) => {
                    notice.set(Some("Risk created.".to_owned()));
                    create_open.set(false);
                    create_code.set(String::new());
                    create_title.set(String::new());
                    create_probability.set(String::new());
                    create_owner_job.set(String::new());
                    create_owner_role.set(String::new());
                    create_link_ref.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(text) => create_error.set(Some(text)),
            }
        });
    });

    let create_disabled = move || {
        let mode_value = mode.get();
        let scope_ready =
            scope_choice(&mode_value, &programme_id.get(), &project_id.get()).is_some();
        !scope_ready
            || create_code.get().trim().is_empty()
            || create_title.get().trim().is_empty()
            || create_probability.get().trim().is_empty()
            || (create_owner_job.get().trim().is_empty()
                && create_owner_role.get().trim().is_empty())
            || create_review_at.get().trim().is_empty()
            || create_link_ref.get().trim().is_empty()
    };

    // ── action panels ────────────────────────────────────────────────────────────────────────
    let panel_risk = RwSignal::new(Option::<Value>::None);
    let panel_kind = RwSignal::new(String::new());

    let edit_response = RwSignal::new(String::new());
    let edit_response_category = RwSignal::new(String::new());
    let edit_action_owner = RwSignal::new(String::new());
    let edit_probability_after = RwSignal::new(String::new());
    let edit_impact_after = RwSignal::new(String::new());
    let edit_residual_note = RwSignal::new(String::new());
    let edit_review_at = RwSignal::new(String::new());
    let edit_status = RwSignal::new(String::new());
    let edit_error = RwSignal::new(Option::<String>::None);

    let mit_title = RwSignal::new(String::new());
    let mit_body = RwSignal::new(String::new());
    let mit_risk_reduction = RwSignal::new("13".to_owned());
    let mit_error = RwSignal::new(Option::<String>::None);
    let mit_busy = RwSignal::new(false);

    let link_card_id = RwSignal::new(String::new());
    let link_error = RwSignal::new(Option::<String>::None);

    let close_panel = Callback::new(move |_: ()| {
        panel_risk.set(None);
        panel_kind.set(String::new());
        edit_error.set(None);
        mit_error.set(None);
        link_error.set(None);
    });

    let open_edit = Callback::new(move |row: Value| {
        edit_response.set(text(&row, "response"));
        edit_response_category.set(text(&row, "response_category"));
        edit_action_owner.set(text(&row, "action_owner_job_id"));
        let probability_after = row
            .get("probability_after")
            .and_then(Value::as_str)
            .or_else(|| row.get("residual_probability").and_then(Value::as_str))
            .unwrap_or_default()
            .to_owned();
        edit_probability_after.set(probability_after);
        let impact_after = value_i64(&row, "impact_after")
            .or_else(|| value_i64(&row, "residual_impact"))
            .map(|value| value.to_string())
            .unwrap_or_default();
        edit_impact_after.set(impact_after);
        edit_residual_note.set(text(&row, "residual_note"));
        edit_review_at.set(text(&row, "review_at"));
        edit_status.set(text(&row, "status"));
        edit_error.set(None);
        mit_error.set(None);
        link_error.set(None);
        panel_kind.set("edit".to_owned());
        panel_risk.set(Some(row));
    });

    let submit_edit = Callback::new(move |_: ()| {
        let Some(row) = panel_risk.get_untracked() else {
            return;
        };
        let risk_id = text(&row, "id");
        if risk_id.is_empty() {
            edit_error.set(Some("The risk row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        let mut input = Map::new();
        input.insert("id".to_owned(), json!(risk_id));
        for (key, value) in [
            ("status", edit_status.get_untracked().trim().to_owned()),
            ("response", edit_response.get_untracked().trim().to_owned()),
            (
                "response_category",
                edit_response_category.get_untracked().trim().to_owned(),
            ),
            (
                "action_owner_job_id",
                edit_action_owner.get_untracked().trim().to_owned(),
            ),
            (
                "probability_after",
                edit_probability_after.get_untracked().trim().to_owned(),
            ),
            (
                "residual_note",
                edit_residual_note.get_untracked().trim().to_owned(),
            ),
            (
                "review_at",
                edit_review_at.get_untracked().trim().to_owned(),
            ),
        ] {
            if !value.is_empty() {
                input.insert(key.to_owned(), json!(value));
            }
        }
        let impact_text = edit_impact_after.get_untracked();
        let impact_text = impact_text.trim();
        if !impact_text.is_empty() {
            match impact_text.parse::<i64>() {
                Ok(impact) => {
                    input.insert("impact_after".to_owned(), json!(impact));
                }
                Err(_) => {
                    edit_error.set(Some("impact_after must be a number.".to_owned()));
                    return;
                }
            }
        }
        edit_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(ctx, "registers.update", Value::Object(input), version).await {
                Ok(_) => {
                    notice.set(Some("Mitigation plan saved.".to_owned()));
                    panel_risk.set(None);
                    panel_kind.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => edit_error.set(Some(message)),
            }
        });
    });

    let open_mitigate = Callback::new(move |row: Value| {
        let code = dash(&row, "code");
        let title = dash(&row, "title");
        mit_title.set(format!("Mitigation: {code} {title}"));
        let response = text(&row, "response");
        mit_body.set(if response.is_empty() {
            format!("Mitigates risk {code}: {title}")
        } else {
            format!("Mitigates risk {code}: {title}\n\n{response}")
        });
        mit_risk_reduction.set("13".to_owned());
        mit_error.set(None);
        edit_error.set(None);
        link_error.set(None);
        panel_kind.set("mitigate".to_owned());
        panel_risk.set(Some(row));
    });

    let submit_mitigation = Callback::new(move |_: ()| {
        let Some(row) = panel_risk.get_untracked() else {
            return;
        };
        let risk_id = text(&row, "id");
        if risk_id.is_empty() {
            mit_error.set(Some("The risk row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        let links = row.get("links").cloned();
        let selected_project = if mode.get_untracked() == "project" {
            project_id.get_untracked()
        } else {
            String::new()
        };
        let project_for_risk = risk_project_id(&row, &selected_project);
        if project_for_risk.is_empty() {
            mit_error.set(Some(
                "A mitigation work package requires a project-scoped risk.".to_owned(),
            ));
            return;
        }
        let title = mit_title.get_untracked().trim().to_owned();
        let body = mit_body.get_untracked().trim().to_owned();
        let risk_reduction = mit_risk_reduction
            .get_untracked()
            .trim()
            .parse::<i64>()
            .unwrap_or(13);
        if title.is_empty() {
            mit_error.set(Some("A work package title is required.".to_owned()));
            return;
        }
        mit_busy.set(true);
        mit_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match create_mitigation_work_package(
                ctx,
                &project_for_risk,
                &risk_id,
                version,
                links.as_ref(),
                &title,
                &body,
                risk_reduction,
            )
            .await
            {
                Ok(card_id) => {
                    mit_busy.set(false);
                    notice.set(Some(format!(
                        "Mitigation work package created and linked to card {card_id}."
                    )));
                    panel_risk.set(None);
                    panel_kind.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => {
                    mit_busy.set(false);
                    mit_error.set(Some(message));
                }
            }
        });
    });

    let open_link = Callback::new(move |row: Value| {
        link_card_id.set(String::new());
        link_error.set(None);
        edit_error.set(None);
        mit_error.set(None);
        panel_kind.set("link".to_owned());
        panel_risk.set(Some(row));
    });

    let submit_link = Callback::new(move |_: ()| {
        let Some(row) = panel_risk.get_untracked() else {
            return;
        };
        let risk_id = text(&row, "id");
        if risk_id.is_empty() {
            link_error.set(Some("The risk row has no id.".to_owned()));
            return;
        }
        let card_id = link_card_id.get_untracked().trim().to_owned();
        if card_id.is_empty() {
            link_error.set(Some("A card id is required.".to_owned()));
            return;
        }
        let links = append_card(row.get("links"), &card_id);
        let version = value_i64(&row, "version");
        link_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "registers.update",
                json!({ "id": risk_id, "links": links }),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some(format!("Linked card {card_id} to the risk.")));
                    panel_risk.set(None);
                    panel_kind.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => link_error.set(Some(message)),
            }
        });
    });

    // ── view ────────────────────────────────────────────────────────────────────────────────
    view! {
        <div class="page" data-ds="studio" aria-labelledby="risks-title" data-testid="risks-screen">
            <div class="page-head">
                <div>
                    <span class="eyebrow">"Portfolio & plan"</span>
                    <h1 id="risks-title">"Risks"</h1>
                    <p class="muted">
                        "The served risk dashboard: exposure heatmaps, overdue reviews, mitigation plans and work-package progress."
                    </p>
                </div>
                <button class="btn" data-testid="risk-refresh" on:click=move |_| refresh.update(|count| *count += 1)>
                    "Refresh"
                </button>
            </div>

            {move || notice.get().map(|message| view! {
                <p class="notice" role="status" data-testid="risk-notice">{message}</p>
            })}

            <section class="panel" data-testid="risk-scope">
                <div class="panel-head"><h2>"Scope"</h2></div>
                <div class="panel-body">
                    <div class="row">
                        <label class="field">
                            <span>"Scope"</span>
                            <select
                                data-testid="risk-scope-mode"
                                on:change=move |event| mode.set(event_target_value(&event))
                            >
                                <option value="programme" selected=move || mode.get() == "programme">
                                    "Programme"
                                </option>
                                <option value="project" selected=move || mode.get() == "project">
                                    "Project"
                                </option>
                            </select>
                        </label>
                        {move || if mode.get() == "project" {
                            view! {
                                <label class="field">
                                    <span>"Project"</span>
                                    <select
                                        data-testid="risk-scope-project"
                                        on:change=move |event| project_id.set(event_target_value(&event))
                                    >
                                        <option value="">"Choose a project…"</option>
                                        {match options.get() {
                                            Some(Ok(loaded)) => loaded
                                                .projects
                                                .iter()
                                                .map(|project| {
                                                    let id = project.id.clone();
                                                    let id_for_selected = id.clone();
                                                    let label = if project.key.trim().is_empty() {
                                                        project.name.clone()
                                                    } else {
                                                        format!("{} · {}", project.key, project.name)
                                                    };
                                                    view! {
                                                        <option
                                                            value=id
                                                            selected=move || project_id.get() == id_for_selected
                                                        >
                                                            {label}
                                                        </option>
                                                    }
                                                })
                                                .collect_view()
                                                .into_any(),
                                            Some(Err(error)) => view! {
                                                <option value="" disabled=move || true>
                                                    {format!("Projects unavailable: {error}")}
                                                </option>
                                            }.into_any(),
                                            None => view! {
                                                <option value="" disabled=move || true>"Loading projects…"</option>
                                            }.into_any(),
                                        }}
                                    </select>
                                </label>
                                <label class="field">
                                    <span>"Or project id"</span>
                                    <input
                                        class="input mono"
                                        data-testid="risk-scope-project-id"
                                        prop:value=move || project_id.get()
                                        on:input=move |event| project_id.set(event_target_value(&event))
                                    />
                                </label>
                            }.into_any()
                        } else {
                            view! {
                                <label class="field">
                                    <span>"Programme"</span>
                                    <select
                                        data-testid="risk-scope-programme"
                                        on:change=move |event| programme_id.set(event_target_value(&event))
                                    >
                                        <option value="">"Choose a programme…"</option>
                                        {match options.get() {
                                            Some(Ok(loaded)) => loaded
                                                .programmes
                                                .iter()
                                                .map(|programme| {
                                                    let id = programme.id.clone();
                                                    let id_for_selected = id.clone();
                                                    let label = programme.name.clone();
                                                    view! {
                                                        <option
                                                            value=id
                                                            selected=move || programme_id.get() == id_for_selected
                                                        >
                                                            {label}
                                                        </option>
                                                    }
                                                })
                                                .collect_view()
                                                .into_any(),
                                            Some(Err(error)) => view! {
                                                <option value="" disabled=move || true>
                                                    {format!("Programmes unavailable: {error}")}
                                                </option>
                                            }.into_any(),
                                            None => view! {
                                                <option value="" disabled=move || true>"Loading programmes…"</option>
                                            }.into_any(),
                                        }}
                                    </select>
                                </label>
                                <label class="field">
                                    <span>"Or programme id"</span>
                                    <input
                                        class="input mono"
                                        data-testid="risk-scope-programme-id"
                                        prop:value=move || programme_id.get()
                                        on:input=move |event| programme_id.set(event_target_value(&event))
                                    />
                                </label>
                            }.into_any()
                        }}
                    </div>
                    {move || match options.get() {
                        Some(Err(error)) => view! {
                            <ErrorPanel error=error on_retry=retry_options/>
                        }.into_any(),
                        _ => view! { <span hidden=true></span> }.into_any(),
                    }}
                </div>
            </section>

            {move || if !ctx.has_action("registers.create") {
                view! {
                    <p class="muted" role="note" data-testid="risk-create-unavailable">
                        "registers.create is not in this role's manifest, so a risk cannot be created here."
                    </p>
                }.into_any()
            } else {
                let min_review_date = minimum_review_date.clone();
                view! {
                    <section class="panel" data-testid="risk-create-panel">
                        <div class="panel-head">
                            <h2>"New risk"</h2>
                            <button
                                class="btn small"
                                data-testid="risk-create-open"
                                on:click=move |_| create_open.update(|open| *open = !*open)
                            >
                                {move || if create_open.get() { "Cancel" } else { "Add risk" }}
                            </button>
                        </div>
                        {move || {
                            if !create_open.get() {
                                return view! { <span hidden=true></span> }.into_any();
                            }
                            let submit = submit_create.clone();
                            let close = create_open;
                            let min_review_date = min_review_date.clone();
                            view! {
                                <div class="panel-body" data-testid="risk-create-form">
                                    <label class="field">
                                        <span>"Code"</span>
                                        <input
                                            class="input mono"
                                            data-testid="risk-create-code"
                                            placeholder="R-01"
                                            prop:value=move || create_code.get()
                                            on:input=move |event| create_code.set(event_target_value(&event))
                                        />
                                    </label>
                                    <label class="field">
                                        <span>"Title"</span>
                                        <input
                                            class="input"
                                            data-testid="risk-create-title"
                                            placeholder="what could happen"
                                            prop:value=move || create_title.get()
                                            on:input=move |event| create_title.set(event_target_value(&event))
                                        />
                                    </label>
                                    <label class="field">
                                        <span>"Probability"</span>
                                        <input
                                            class="input"
                                            data-testid="risk-create-probability"
                                            placeholder="low · medium · high · 1–5"
                                            prop:value=move || create_probability.get()
                                            on:input=move |event| create_probability.set(event_target_value(&event))
                                        />
                                    </label>
                                    <label class="field">
                                        <span>"Impact (1–5)"</span>
                                        <select
                                            data-testid="risk-create-impact"
                                            on:change=move |event| create_impact.set(event_target_value(&event))
                                        >
                                            {(1..=5).map(|value| {
                                                let text = value.to_string();
                                                let value_text = text.clone();
                                                let selected = value == 3;
                                                view! {
                                                    <option value=value_text selected=selected>
                                                        {text}
                                                    </option>
                                                }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label class="field">
                                        <span>"Owner job id"</span>
                                        <input
                                            class="input mono"
                                            data-testid="risk-create-owner-job"
                                            placeholder="job_catalogue id (or use the owner role)"
                                            prop:value=move || create_owner_job.get()
                                            on:input=move |event| create_owner_job.set(event_target_value(&event))
                                        />
                                    </label>
                                    <label class="field">
                                        <span>"Or owner role"</span>
                                        <input
                                            class="input"
                                            data-testid="risk-create-owner-role"
                                            placeholder="e.g. programme manager"
                                            prop:value=move || create_owner_role.get()
                                            on:input=move |event| create_owner_role.set(event_target_value(&event))
                                        />
                                    </label>
                                    <label class="field">
                                        <span>"Review at (future date)"</span>
                                        <input
                                            class="input"
                                            type="date"
                                            data-testid="risk-create-review-at"
                                            min=min_review_date
                                            prop:value=move || create_review_at.get()
                                            on:input=move |event| create_review_at.set(event_target_value(&event))
                                        />
                                    </label>
                                    <label class="field">
                                        <span>"Link kind"</span>
                                        <select
                                            data-testid="risk-create-link-kind"
                                            on:change=move |event| create_link_kind.set(event_target_value(&event))
                                        >
                                            <option value="card">"Card"</option>
                                            <option value="requirement">"Requirement"</option>
                                            <option value="decision">"Decision"</option>
                                        </select>
                                    </label>
                                    <label class="field">
                                        <span>"Link reference"</span>
                                        <input
                                            class="input"
                                            data-testid="risk-create-link-ref"
                                            placeholder="card id or objective / decision reference"
                                            prop:value=move || create_link_ref.get()
                                            on:input=move |event| create_link_ref.set(event_target_value(&event))
                                        />
                                    </label>
                                    <div class="row">
                                        <button
                                            class="btn primary"
                                            data-testid="risk-create-submit"
                                            disabled=move || create_disabled()
                                            on:click=move |_| submit.run(())
                                        >
                                            "Create risk"
                                        </button>
                                        <button class="btn" on:click=move |_| close.set(false)>
                                            "Close"
                                        </button>
                                    </div>
                                    {move || create_error.get().map(|message| view! {
                                        <p class="notice" role="alert" data-testid="risk-create-error">{message}</p>
                                    })}
                                </div>
                            }.into_any()
                        }}
                    </section>
                }.into_any()
            }}

            {move || {
                if !ctx.has_action("risks.dashboard") {
                    return view! {
                        <p class="muted" role="note" data-testid="risks-permission-absent">
                            "risks.dashboard is not in this role's manifest, so the risk dashboard is unavailable to your role."
                        </p>
                    }.into_any();
                }
                if scope_choice(&mode.get(), &programme_id.get(), &project_id.get()).is_none() {
                    return view! {
                        <Empty message="Choose a programme or project to load the risk dashboard.".to_owned()/>
                    }.into_any();
                }
                match dashboard.get() {
                    None => view! {
                        <p class="muted" data-testid="risk-dashboard-loading">"Reading the risk dashboard…"</p>
                    }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="panel problem" role="alert" data-testid="risk-dashboard-error">
                            <h2>"Risk dashboard unavailable"</h2>
                            <p>{error}</p>
                        </div>
                    }.into_any(),
                    Some(Ok(data)) => {
                        let totals = data.get("totals").cloned().unwrap_or(Value::Null);
                        let risks = data
                            .get("risks")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let inherent = data
                            .get("inherent_heatmap")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let residual = data
                            .get("residual_heatmap")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let generated_on = text(&data, "generated_on");
                        let tiles = view! {
                            <div class="tiles" data-testid="risk-tiles">
                                <Tile
                                    label="Total".to_owned()
                                    value=count_text(&totals, "total")
                                    detail="risks in scope".to_owned()
                                />
                                <Tile
                                    label="Open".to_owned()
                                    value=count_text(&totals, "open")
                                    detail="open risks".to_owned()
                                />
                                <Tile
                                    label="Overdue reviews".to_owned()
                                    value=count_text(&totals, "overdue_reviews")
                                    detail="review date passed".to_owned()
                                />
                                <Tile
                                    label="Accepted".to_owned()
                                    value=count_text(&totals, "accepted")
                                    detail=format!("mitigated: {}", count_text(&totals, "mitigated"))
                                />
                            </div>
                        };
                        let heatmaps = view! {
                            <div class="grid two" data-testid="risk-heatmaps">
                                <HeatmapPanel
                                    title="Inherent heatmap".to_owned()
                                    testid="risk-heatmap-inherent".to_owned()
                                    cells=inherent
                                />
                                <HeatmapPanel
                                    title="Residual heatmap".to_owned()
                                    testid="risk-heatmap-residual".to_owned()
                                    cells=residual
                                />
                            </div>
                        };
                        let body = if risks.is_empty() {
                            view! {
                                <Empty message="No risks in this scope".to_owned()/>
                            }.into_any()
                        } else {
                            let overdue: Vec<Value> = risks
                                .iter()
                                .filter(|row| {
                                    row.get("overdue")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false)
                                })
                                .cloned()
                                .collect();
                            let overdue_count = overdue.len();
                            let overdue_view = view! {
                                <section class="panel" data-testid="risk-overdue-queue">
                                    <div class="panel-head">
                                        <h2>"Overdue review queue"</h2>
                                        <span class="badge">{overdue_count}</span>
                                    </div>
                                    <div class="panel-body">
                                        {if overdue.is_empty() {
                                            view! {
                                                <Empty message="No overdue reviews in this scope.".to_owned()/>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <table class="table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Code"</th>
                                                            <th>"Title"</th>
                                                            <th>"Owner"</th>
                                                            <th>"Review at"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {overdue.into_iter().map(|row| view! {
                                                            <tr data-testid="risk-overdue-row">
                                                                <td class="mono">{dash(&row, "code")}</td>
                                                                <td>{dash(&row, "title")}</td>
                                                                <td>{owner_label(&row)}</td>
                                                                <td>{dash(&row, "review_at")}</td>
                                                            </tr>
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            }.into_any()
                                        }}
                                    </div>
                                </section>
                            };
                            let risk_count = risks.len();
                            let risk_rows = risks
                                .into_iter()
                                .map(|row| {
                                    let row_id = text(&row, "id");
                                    let code = dash(&row, "code");
                                    let title = dash(&row, "title");
                                    let score = value_i64(&row, "score")
                                        .map(|value| value.to_string())
                                        .unwrap_or_else(|| "—".to_owned());
                                    let band = dash(&row, "band");
                                    let status_value = dash(&row, "status");
                                    let owner = owner_label(&row);
                                    let review_at = dash(&row, "review_at");
                                    let overdue_flag = row
                                        .get("overdue")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false);
                                    let progress = mitigation_progress(&row);
                                    let active = row
                                        .get("mitigation_work_packages")
                                        .and_then(|value| value_i64(value, "active"))
                                        .map(|value| value.to_string())
                                        .unwrap_or_else(|| "—".to_owned());
                                    let residual_value = residual_score(&row)
                                        .map(|value| value.to_string())
                                        .unwrap_or_else(|| "—".to_owned());
                                    let selected_project = if mode.get_untracked() == "project" {
                                        project_id.get_untracked()
                                    } else {
                                        String::new()
                                    };
                                    let project_for_risk =
                                        risk_project_id(&row, &selected_project);
                                    let can_mitigate = !project_for_risk.is_empty()
                                        && ctx.has_action("cards.create")
                                        && ctx.has_action("wbs.create")
                                        && ctx.has_action("registers.update");
                                    let can_link = ctx.has_action("registers.update");
                                    let edit_disabled = !ctx.has_action("registers.update");
                                    let mitigate_reason = if project_for_risk.is_empty() {
                                        "A mitigation work package requires a project-scoped risk.".to_owned()
                                    } else {
                                        "cards.create, wbs.create or registers.update is not in this role's manifest.".to_owned()
                                    };
                                    let edit_row = row.clone();
                                    let mit_row = row.clone();
                                    let link_row = row.clone();
                                    let edit_cb = open_edit.clone();
                                    let mit_cb = open_mitigate.clone();
                                    let link_cb = open_link.clone();
                                    let mitigate_note = mitigate_reason.clone();
                                    view! {
                                        <tr
                                            data-testid="risk-row"
                                            data-risk-id=row_id.clone()
                                            data-band=band.clone()
                                        >
                                            <td class="mono">{code}</td>
                                            <td><strong>{title}</strong></td>
                                            <td data-testid="risk-score-band">
                                                {format!("{score} · {band}")}
                                            </td>
                                            <td><StatusPill status=status_value.clone()/></td>
                                            <td>{owner}</td>
                                            <td>{review_at}</td>
                                            <td data-testid="risk-row-overdue">
                                                {if overdue_flag { "overdue" } else { "no" }}
                                            </td>
                                            <td data-testid="risk-mitigation-progress">
                                                {format!("{progress} (active {active})")}
                                            </td>
                                            <td data-testid="risk-residual-score">{residual_value}</td>
                                            <td>
                                                <div class="row">
                                                    <button
                                                        class="btn small"
                                                        data-testid="risk-edit"
                                                        disabled=edit_disabled
                                                        on:click=move |_| edit_cb.run(edit_row.clone())
                                                    >
                                                        "Edit mitigation plan"
                                                    </button>
                                                    <button
                                                        class="btn small"
                                                        data-testid="risk-mitigate"
                                                        disabled=!can_mitigate
                                                        title=mitigate_reason.clone()
                                                        on:click=move |_| mit_cb.run(mit_row.clone())
                                                    >
                                                        "Create mitigation work package"
                                                    </button>
                                                    {(!can_mitigate).then(move || view! {
                                                        <span class="muted" data-testid="risk-mitigate-unavailable">
                                                            {mitigate_note}
                                                        </span>
                                                    })}
                                                    <button
                                                        class="btn small"
                                                        data-testid="risk-link"
                                                        disabled=!can_link
                                                        on:click=move |_| link_cb.run(link_row.clone())
                                                    >
                                                        "Link existing card"
                                                    </button>
                                                </div>
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view();
                            view! {
                                {overdue_view}
                                <section class="panel" data-testid="risk-table-panel">
                                    <div class="panel-head">
                                        <h2>"Risks"</h2>
                                        <span class="badge">{risk_count}</span>
                                    </div>
                                    <div class="panel-body">
                                        <table class="table" data-testid="risk-table">
                                            <thead>
                                                <tr>
                                                    <th>"Code"</th>
                                                    <th>"Title"</th>
                                                    <th>"Score / band"</th>
                                                    <th>"Status"</th>
                                                    <th>"Owner"</th>
                                                    <th>"Review at"</th>
                                                    <th>"Overdue"</th>
                                                    <th>"Mitigation (done/total)"</th>
                                                    <th>"Residual score"</th>
                                                    <th>"Actions"</th>
                                                </tr>
                                            </thead>
                                            <tbody>{risk_rows}</tbody>
                                        </table>
                                    </div>
                                </section>
                            }.into_any()
                        };
                        view! {
                            <div data-testid="risk-dashboard">
                                <p class="muted" data-testid="risk-generated-on">
                                    {format!(
                                        "Generated on {}",
                                        if generated_on.is_empty() { "—".to_owned() } else { generated_on }
                                    )}
                                </p>
                                {tiles}
                                {heatmaps}
                                {body}
                            </div>
                        }.into_any()
                    }
                }
            }}

            {move || match (panel_risk.get(), panel_kind.get()) {
                (Some(row), kind) if kind == "edit" => {
                    let close = close_panel.clone();
                    let save = submit_edit.clone();
                    let current_status = status_options(&edit_status.get());
                    let current_category = response_category_options(&edit_response_category.get());
                    view! {
                        <section class="panel" data-testid="risk-edit-panel">
                            <div class="panel-head">
                                <h2>
                                    {format!(
                                        "Edit mitigation plan — {} {}",
                                        dash(&row, "code"),
                                        dash(&row, "title")
                                    )}
                                </h2>
                                <button class="btn small" on:click=move |_| close.run(())>"Close"</button>
                            </div>
                            <div class="panel-body">
                                <label class="field">
                                    <span>"Status"</span>
                                    <select
                                        data-testid="risk-edit-status"
                                        on:change=move |event| edit_status.set(event_target_value(&event))
                                    >
                                        {current_status.into_iter().map(|option| {
                                            let value = option.clone();
                                            let label = option_label(&option);
                                            let selected_value = value.clone();
                                            view! {
                                                <option
                                                    value=value
                                                    selected=move || edit_status.get() == selected_value
                                                >
                                                    {label}
                                                </option>
                                            }
                                        }).collect_view()}
                                    </select>
                                </label>
                                <label class="field">
                                    <span>"Response"</span>
                                    <textarea
                                        rows="2"
                                        data-testid="risk-edit-response"
                                        prop:value=move || edit_response.get()
                                        on:input=move |event| edit_response.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <label class="field">
                                    <span>"Response category"</span>
                                    <select
                                        data-testid="risk-edit-response-category"
                                        on:change=move |event| edit_response_category.set(event_target_value(&event))
                                    >
                                        {current_category.into_iter().map(|option| {
                                            let value = option.clone();
                                            let label = option_label(&option);
                                            let selected_value = value.clone();
                                            view! {
                                                <option
                                                    value=value
                                                    selected=move || edit_response_category.get() == selected_value
                                                >
                                                    {label}
                                                </option>
                                            }
                                        }).collect_view()}
                                    </select>
                                </label>
                                <label class="field">
                                    <span>"Action owner job id"</span>
                                    <input
                                        class="input mono"
                                        data-testid="risk-edit-action-owner"
                                        prop:value=move || edit_action_owner.get()
                                        on:input=move |event| edit_action_owner.set(event_target_value(&event))
                                    />
                                </label>
                                <label class="field">
                                    <span>"Probability after"</span>
                                    <input
                                        class="input"
                                        data-testid="risk-edit-probability-after"
                                        placeholder="low · medium · high · 1–5"
                                        prop:value=move || edit_probability_after.get()
                                        on:input=move |event| edit_probability_after.set(event_target_value(&event))
                                    />
                                </label>
                                <label class="field">
                                    <span>"Impact after (1–5)"</span>
                                    <select
                                        data-testid="risk-edit-impact-after"
                                        on:change=move |event| edit_impact_after.set(event_target_value(&event))
                                    >
                                        {impact_options().into_iter().map(|option| {
                                            let value = option.clone();
                                            let label = option_label(&option);
                                            let selected_value = value.clone();
                                            view! {
                                                <option
                                                    value=value
                                                    selected=move || edit_impact_after.get() == selected_value
                                                >
                                                    {label}
                                                </option>
                                            }
                                        }).collect_view()}
                                    </select>
                                </label>
                                <label class="field">
                                    <span>"Residual note"</span>
                                    <textarea
                                        rows="2"
                                        data-testid="risk-edit-residual-note"
                                        prop:value=move || edit_residual_note.get()
                                        on:input=move |event| edit_residual_note.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <label class="field">
                                    <span>"Review at"</span>
                                    <input
                                        class="input"
                                        type="date"
                                        data-testid="risk-edit-review-at"
                                        prop:value=move || edit_review_at.get()
                                        on:input=move |event| edit_review_at.set(event_target_value(&event))
                                    />
                                </label>
                                <div class="row">
                                    <button
                                        class="btn primary"
                                        data-testid="risk-edit-save"
                                        on:click=move |_| save.run(())
                                    >
                                        "Save mitigation plan"
                                    </button>
                                </div>
                                {move || edit_error.get().map(|message| view! {
                                    <p class="notice" role="alert" data-testid="risk-edit-error">{message}</p>
                                })}
                            </div>
                        </section>
                    }.into_any()
                }
                (Some(row), kind) if kind == "mitigate" => {
                    let close = close_panel.clone();
                    let submit = submit_mitigation.clone();
                    let selected_project = if mode.get_untracked() == "project" {
                        project_id.get_untracked()
                    } else {
                        String::new()
                    };
                    let project_for_risk = risk_project_id(&row, &selected_project);
                    view! {
                        <section class="panel" data-testid="risk-mitigate-panel">
                            <div class="panel-head">
                                <h2>
                                    {format!(
                                        "Create mitigation work package — {} {}",
                                        dash(&row, "code"),
                                        dash(&row, "title")
                                    )}
                                </h2>
                                <button class="btn small" on:click=move |_| close.run(())>"Close"</button>
                            </div>
                            <div class="panel-body">
                                <p class="muted">
                                    {format!("Creates a card and a WBS work package in project {project_for_risk}, then appends the card to links.cards.")}
                                </p>
                                <label class="field">
                                    <span>"Work package title"</span>
                                    <input
                                        class="input"
                                        data-testid="risk-mitigate-title"
                                        prop:value=move || mit_title.get()
                                        on:input=move |event| mit_title.set(event_target_value(&event))
                                    />
                                </label>
                                <label class="field">
                                    <span>"Description"</span>
                                    <textarea
                                        rows="3"
                                        data-testid="risk-mitigate-body"
                                        prop:value=move || mit_body.get()
                                        on:input=move |event| mit_body.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <label class="field">
                                    <span>"WSJF risk reduction (1–20)"</span>
                                    <input
                                        class="input"
                                        type="number"
                                        min="1"
                                        max="20"
                                        data-testid="risk-mitigate-risk-reduction"
                                        prop:value=move || mit_risk_reduction.get()
                                        on:input=move |event| mit_risk_reduction.set(event_target_value(&event))
                                    />
                                </label>
                                <div class="row">
                                    <button
                                        class="btn primary"
                                        data-testid="risk-mitigate-submit"
                                        disabled=move || {
                                            mit_busy.get() || mit_title.get().trim().is_empty()
                                        }
                                        on:click=move |_| submit.run(())
                                    >
                                        {move || if mit_busy.get() {
                                            "Creating work package…"
                                        } else {
                                            "Create mitigation work package"
                                        }}
                                    </button>
                                </div>
                                {move || mit_error.get().map(|message| view! {
                                    <p class="notice" role="alert" data-testid="risk-mitigate-error">{message}</p>
                                })}
                            </div>
                        </section>
                    }.into_any()
                }
                (Some(row), kind) if kind == "link" => {
                    let close = close_panel.clone();
                    let submit = submit_link.clone();
                    view! {
                        <section class="panel" data-testid="risk-link-panel">
                            <div class="panel-head">
                                <h2>
                                    {format!(
                                        "Link existing card — {} {}",
                                        dash(&row, "code"),
                                        dash(&row, "title")
                                    )}
                                </h2>
                                <button class="btn small" on:click=move |_| close.run(())>"Close"</button>
                            </div>
                            <div class="panel-body">
                                <p class="muted">
                                    "Appends the card id to this risk's links.cards through registers.update."
                                </p>
                                <label class="field">
                                    <span>"Card id"</span>
                                    <input
                                        class="input mono"
                                        data-testid="risk-link-card-id"
                                        prop:value=move || link_card_id.get()
                                        on:input=move |event| link_card_id.set(event_target_value(&event))
                                    />
                                </label>
                                <div class="row">
                                    <button
                                        class="btn primary"
                                        data-testid="risk-link-submit"
                                        on:click=move |_| submit.run(())
                                    >
                                        "Link card"
                                    </button>
                                </div>
                                {move || link_error.get().map(|message| view! {
                                    <p class="notice" role="alert" data-testid="risk-link-error">{message}</p>
                                })}
                            </div>
                        </section>
                    }.into_any()
                }
                _ => view! { <span hidden=true></span> }.into_any(),
            }}
        </div>
    }
}
