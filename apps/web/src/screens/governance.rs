//! Governance & compliance — the served governance and compliance screens (#2983).
//!
//! One route (`/governance`) with seven tabs: Overview, Policies, Compliance register,
//! Assessments, Findings & CAPA, Exceptions & Waivers, Calendar. The dashboards are read from
//! `governance.dashboard` / `compliance.dashboard`; the registers, assessments, findings and
//! CAPA are read from their own list actions and written through the compliance actions,
//! `approvals.list`/`approvals.decide`, and the existing `cards.create` + `wbs.create` work
//! package path. Every refusal is shown verbatim, naming the action that refused it.

use chrono::{Duration, Utc};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use serde_json::{Map, Value, json};

use crate::api::{ApiError, Invocation, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, fmt_int, short_id};
use crate::models::{ProgrammeOut, ProjectOut};
use crate::screens::v2::load_projects;
use crate::state::AppCtx;

const TABS: [(&str, &str); 7] = [
    ("overview", "Overview"),
    ("policies", "Policies"),
    ("register", "Compliance register"),
    ("assessments", "Assessments"),
    ("findings", "Findings & CAPA"),
    ("exceptions", "Exceptions & Waivers"),
    ("calendar", "Calendar"),
];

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

fn section_count(value: &Value, section: &str, key: &str) -> String {
    value
        .get(section)
        .and_then(|inner| value_i64(inner, key))
        .map(fmt_int)
        .unwrap_or_else(|| "—".to_owned())
}

fn nested_sum(value: &Value, section: &str, keys: &[&str]) -> String {
    let Some(inner) = value.get(section) else {
        return "—".to_owned();
    };
    let mut any = false;
    let mut total = 0i64;
    for key in keys {
        if let Some(number) = value_i64(inner, key) {
            any = true;
            total += number;
        }
    }
    if any {
        fmt_int(total)
    } else {
        "—".to_owned()
    }
}

fn array_len(value: &Value, section: &str) -> String {
    value
        .get(section)
        .and_then(Value::as_array)
        .map(|rows| fmt_int(rows.len() as i64))
        .unwrap_or_else(|| "—".to_owned())
}

fn nested_array_len(value: &Value, section: &str, key: &str) -> String {
    value
        .get(section)
        .and_then(|inner| inner.get(key))
        .and_then(Value::as_array)
        .map(|rows| fmt_int(rows.len() as i64))
        .unwrap_or_else(|| "—".to_owned())
}

fn items(value: &Value) -> Vec<Value> {
    value
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn owner_label(row: &Value) -> String {
    short_id(Some(text(row, "owner_user_id").as_str()))
}

fn unmeasured_text(data: &Value) -> String {
    let Some(unmeasured) = data.get("unmeasured") else {
        return String::new();
    };
    let metrics = unmeasured
        .get("metrics")
        .and_then(Value::as_object)
        .map(|map| map.len())
        .unwrap_or(0);
    let counts = unmeasured
        .get("counts")
        .and_then(Value::as_object)
        .map(|map| map.len())
        .unwrap_or(0);
    if metrics == 0 && counts == 0 {
        return String::new();
    }
    format!(
        "unmeasured: {} metric(s), {} count(s) — {}",
        metrics,
        counts,
        serde_json::to_string(unmeasured).unwrap_or_default()
    )
}

fn coverage_text(section: Option<&Value>) -> String {
    let Some(section) = section else {
        return "unmeasured".to_owned();
    };
    let Some(coverage) = section.get("coverage") else {
        return "unmeasured".to_owned();
    };
    let numerator = value_i64(coverage, "numerator").unwrap_or(0);
    let denominator = value_i64(coverage, "denominator").unwrap_or(0);
    if denominator == 0 {
        "unmeasured".to_owned()
    } else {
        format!("{numerator}/{denominator}")
    }
}

fn map_summary(value: Option<&Value>) -> String {
    let Some(map) = value.and_then(Value::as_object) else {
        return "—".to_owned();
    };
    if map.is_empty() {
        return "—".to_owned();
    }
    map.iter()
        .map(|(key, value)| format!("{key}: {}", opt_i64(value).unwrap_or(0)))
        .collect::<Vec<_>>()
        .join(" · ")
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

fn scope_filter_input(mode: &str, programme_id: &str, project_id: &str) -> Value {
    let mut map = Map::new();
    if let Some((key, id)) = scope_choice(mode, programme_id, project_id) {
        map.insert(key.to_owned(), Value::String(id));
    }
    Value::Object(map)
}

fn today_string() -> String {
    Utc::now().date_naive().to_string()
}

fn date_after_days(days: i64) -> String {
    (Utc::now().date_naive() + Duration::days(days)).to_string()
}

fn evidence_value(raw: &str) -> Value {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Value::Null;
    }
    match serde_json::from_str::<Value>(trimmed) {
        Ok(value @ Value::Object(_)) => value,
        Ok(value @ Value::Array(_)) => value,
        Ok(other) => json!({ "note": other }),
        Err(_) => json!({ "note": trimmed }),
    }
}

fn current_user_id(ctx: AppCtx) -> String {
    ctx.me
        .get_untracked()
        .map(|me| me.principal.id)
        .unwrap_or_default()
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
    if ctx.has_action("programmes.list")
        && let Ok(invocation) = client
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
    Ok(ScopeOptions {
        programmes,
        projects,
    })
}

/// Create a card on the project's live lane and a WBS work package linked to it — the same
/// `cards.create` → `wbs.create` path the risk mitigation flow uses.
async fn create_remediation_work_package(
    ctx: AppCtx,
    project_id: &str,
    title: &str,
    body: &str,
) -> Result<(String, String), String> {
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
        .ok_or_else(|| "the project has no board for a remediation card".to_owned())?;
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
        .ok_or_else(|| "the project's board has no live lane for a remediation card".to_owned())?;
    let card_types = invoke_verbatim(ctx, "card_types.list", json!({}), None)
        .await?
        .output;
    let type_items = card_types
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| "card_types.list returned no items".to_owned())?;
    let card_type_code = type_items
        .iter()
        .find(|row| row["code"] == "feature")
        .or_else(|| type_items.first())
        .and_then(|row| row["code"].as_str())
        .map(str::to_owned)
        .ok_or_else(|| "the tenant has no active card type for a remediation card".to_owned())?;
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
    });
    if !body.is_empty() {
        wbs_input["body"] = json!(body);
    }
    let wbs = invoke_verbatim(ctx, "wbs.create", wbs_input, None).await?;
    let work_package_id = wbs
        .output
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "wbs.create returned no work package id".to_owned())?;
    Ok((card_id, work_package_id))
}

// ── Overview ─────────────────────────────────────────────────────────────────────────────

#[component]
fn OverviewTab(
    mode: RwSignal<String>,
    programme_id: RwSignal<String>,
    project_id: RwSignal<String>,
    refresh: RwSignal<u32>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

    let governance = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let m = mode.get();
        let p = programme_id.get();
        let pr = project_id.get();
        let granted = ctx.has_action("governance.dashboard");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            let Some((key, id)) = scope_choice(&m, &p, &pr) else {
                return Ok(Value::Null);
            };
            let mut input = Map::new();
            input.insert(key.to_owned(), Value::String(id));
            invoke_verbatim(ctx, "governance.dashboard", Value::Object(input), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    let compliance = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let m = mode.get();
        let p = programme_id.get();
        let pr = project_id.get();
        let granted = ctx.has_action("compliance.dashboard");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            let Some((key, id)) = scope_choice(&m, &p, &pr) else {
                return Ok(Value::Null);
            };
            let mut input = Map::new();
            input.insert(key.to_owned(), Value::String(id));
            invoke_verbatim(ctx, "compliance.dashboard", Value::Object(input), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    // Body editor: `governance.bodies_update` is version-guarded.
    let body_row = RwSignal::new(Option::<Value>::None);
    let body_charter = RwSignal::new(String::new());
    let body_status = RwSignal::new(String::new());
    let body_members = RwSignal::new(String::new());
    let body_limits = RwSignal::new(String::new());
    let body_error = RwSignal::new(Option::<String>::None);

    let open_body = Callback::new(move |row: Value| {
        body_charter.set(text(&row, "charter"));
        body_status.set(text(&row, "status"));
        body_members.set(
            row.get("members")
                .map(|value| serde_json::to_string_pretty(value).unwrap_or_default())
                .unwrap_or_default(),
        );
        body_limits.set(
            row.get("decision_limits")
                .map(|value| serde_json::to_string_pretty(value).unwrap_or_default())
                .unwrap_or_default(),
        );
        body_error.set(None);
        body_row.set(Some(row));
    });

    let submit_body = Callback::new(move |_: ()| {
        let Some(row) = body_row.get_untracked() else {
            return;
        };
        let id = text(&row, "id");
        if id.is_empty() {
            body_error.set(Some("The governance body row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        // An active body's charter, members and decision limits are frozen by the board's
        // commissioning decision (`active_body_edit_refused`), so the editor never resubmits
        // them; only unambiguous changes (a status transition) are sent. Draft bodies stay
        // fully editable.
        let current_status = text(&row, "status");
        let active = current_status == "active";
        let mut input = Map::new();
        input.insert("id".to_owned(), json!(id));
        if !active {
            let charter = body_charter.get_untracked().trim().to_owned();
            if !charter.is_empty() {
                input.insert("charter".to_owned(), json!(charter));
            }
        }
        let status = body_status.get_untracked().trim().to_owned();
        if !status.is_empty() && (!active || status != current_status) {
            input.insert("status".to_owned(), json!(status));
        }
        if !active {
            let members_raw = body_members.get_untracked().trim().to_owned();
            if !members_raw.is_empty() {
                match serde_json::from_str::<Value>(&members_raw) {
                    Ok(value) => {
                        input.insert("members".to_owned(), value);
                    }
                    Err(_) => {
                        body_error.set(Some("members must be valid JSON.".to_owned()));
                        return;
                    }
                }
            }
            let limits_raw = body_limits.get_untracked().trim().to_owned();
            if !limits_raw.is_empty() {
                match serde_json::from_str::<Value>(&limits_raw) {
                    Ok(value) => {
                        input.insert("decision_limits".to_owned(), value);
                    }
                    Err(_) => {
                        body_error.set(Some("decision_limits must be valid JSON.".to_owned()));
                        return;
                    }
                }
            }
        }
        body_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "governance.bodies_update",
                Value::Object(input),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Governance body updated.".to_owned()));
                    body_row.set(None);
                    refresh.update(|count| *count += 1);
                }
                Err(message) => body_error.set(Some(message)),
            }
        });
    });

    let close_body = Callback::new(move |_: ()| {
        body_row.set(None);
        body_error.set(None);
    });

    view! {
        <div data-testid="governance-overview">
            {move || {
                if !ctx.has_action("governance.dashboard") {
                    return view! {
                        <p class="muted" role="note" data-testid="governance-permission-absent">
                            "governance.dashboard is not in this role's manifest, so the governance posture is unavailable to your role."
                        </p>
                    }.into_any();
                }
                if scope_choice(&mode.get(), &programme_id.get(), &project_id.get()).is_none() {
                    return view! {
                        <Empty message="Choose a programme or project to load the governance dashboard.".to_owned()/>
                    }.into_any();
                }
                match governance.get() {
                    None => view! {
                        <p class="muted" data-testid="governance-dashboard-loading">"Reading the governance dashboard…"</p>
                    }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="panel problem" role="alert" data-testid="governance-dashboard-error">
                            <h2>"Governance dashboard unavailable"</h2>
                            <p>{error}</p>
                        </div>
                    }.into_any(),
                    Some(Ok(data)) => {
                        let generated_on = dash(&data, "generated_on");
                        let source = dash(&data, "source");
                        let unmeasured = unmeasured_text(&data);
                        let tiles = view! {
                            <div class="tiles" data-testid="governance-tiles">
                                <Tile
                                    label="Bodies".to_owned()
                                    value=section_count(&data, "bodies", "total")
                                    detail="governance bodies".to_owned()
                                />
                                <Tile
                                    label="Pending approvals".to_owned()
                                    value=array_len(&data, "pending_approvals")
                                    detail="gates awaiting decision".to_owned()
                                />
                                <Tile
                                    label="Policies due".to_owned()
                                    value=nested_sum(&data, "policies", &["overdue", "due_soon"])
                                    detail=format!("overdue: {}", section_count(&data, "policies", "overdue"))
                                />
                                <Tile
                                    label="RACI gaps".to_owned()
                                    value=nested_array_len(&data, "raci", "gaps")
                                    detail=format!("subjects: {}", section_count(&data, "raci", "subjects"))
                                />
                                <Tile
                                    label="Waivers".to_owned()
                                    value=section_count(&data, "waivers", "total")
                                    detail=format!(
                                        "active {} · expiring {} · expired {}",
                                        section_count(&data, "waivers", "active"),
                                        section_count(&data, "waivers", "expiring"),
                                        section_count(&data, "waivers", "expired"),
                                    )
                                />
                                <Tile
                                    label="Exceptions".to_owned()
                                    value=section_count(&data, "exceptions", "total")
                                    detail=format!(
                                        "open {} · active {} · expiring {}",
                                        section_count(&data, "exceptions", "open"),
                                        section_count(&data, "exceptions", "active"),
                                        section_count(&data, "exceptions", "expiring"),
                                    )
                                />
                            </div>
                        };

                        let body_items = data
                            .get("bodies")
                            .and_then(|bodies| bodies.get("items"))
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let body_count = body_items.len();
                        let has_bodies = !body_items.is_empty();
                        let open_body_cb = open_body.clone();
                        let body_rows = body_items
                            .into_iter()
                            .map(|row| {
                                let row_id = text(&row, "id");
                                let key = dash(&row, "key");
                                let name = dash(&row, "name");
                                let kind = dash(&row, "kind");
                                let status_value = dash(&row, "status");
                                let charter = dash(&row, "charter");
                                let authority = dash(&row, "commissioning_authority");
                                let version = value_i64(&row, "version")
                                    .map(|value| value.to_string())
                                    .unwrap_or_else(|| "—".to_owned());
                                let click_row = row.clone();
                                let open_cb = open_body_cb.clone();
                                view! {
                                    <tr data-testid="governance-body-row" data-id=row_id.clone()>
                                        <td class="mono">{key}</td>
                                        <td>{name}</td>
                                        <td>{kind}</td>
                                        <td><StatusPill status=status_value.clone()/></td>
                                        <td>{charter}</td>
                                        <td>{authority}</td>
                                        <td class="mono">{version}</td>
                                        <td>
                                            <button
                                                class="btn small"
                                                data-testid="governance-body-edit"
                                                on:click=move |_| open_cb.run(click_row.clone())
                                            >
                                                "Edit body"
                                            </button>
                                        </td>
                                    </tr>
                                }
                            })
                            .collect_view();

                        let board_items = data
                            .get("board_decisions")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let has_boards = !board_items.is_empty();
                        let board_rows = board_items
                            .into_iter()
                            .map(|row| {
                                let row_id = text(&row, "id");
                                let gate = dash(&row, "gate");
                                let status_value = dash(&row, "status");
                                let required = value_i64(&row, "required_decisions")
                                    .map(|value| value.to_string())
                                    .unwrap_or_else(|| "—".to_owned());
                                let decisions = row
                                    .get("decisions")
                                    .and_then(Value::as_array)
                                    .map(|rows| rows.len())
                                    .unwrap_or(0)
                                    .to_string();
                                view! {
                                    <tr data-testid="governance-board-decision-row" data-id=row_id.clone()>
                                        <td class="mono">{gate}</td>
                                        <td><StatusPill status=status_value.clone()/></td>
                                        <td>{required}</td>
                                        <td>{decisions}</td>
                                    </tr>
                                }
                            })
                            .collect_view();

                        let pending_items = data
                            .get("pending_approvals")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let has_pending = !pending_items.is_empty();
                        let pending_rows = pending_items
                            .into_iter()
                            .map(|row| {
                                let row_id = text(&row, "id");
                                let gate = dash(&row, "gate");
                                let kind = dash(&row, "kind");
                                let description = row
                                    .get("meta")
                                    .and_then(|meta| meta.get("description"))
                                    .and_then(Value::as_str)
                                    .unwrap_or("—")
                                    .to_owned();
                                let requested_by = short_id(Some(text(&row, "requested_by").as_str()));
                                view! {
                                    <tr data-testid="governance-pending-approval-row" data-id=row_id.clone()>
                                        <td class="mono">{gate}</td>
                                        <td>{kind}</td>
                                        <td>{description}</td>
                                        <td>{requested_by}</td>
                                    </tr>
                                }
                            })
                            .collect_view();

                        let gap_items = data
                            .get("raci")
                            .and_then(|raci| raci.get("gaps"))
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let has_gaps = !gap_items.is_empty();
                        let gap_rows = gap_items
                            .into_iter()
                            .map(|row| {
                                let subject_kind = dash(&row, "subject_kind");
                                let subject_id = short_id(Some(text(&row, "subject_id").as_str()));
                                let letters = row
                                    .get("letters")
                                    .and_then(Value::as_array)
                                    .cloned()
                                    .unwrap_or_default()
                                    .iter()
                                    .filter_map(Value::as_str)
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                view! {
                                    <tr data-testid="governance-raci-gap-row">
                                        <td>{subject_kind}</td>
                                        <td class="mono">{subject_id}</td>
                                        <td>{letters}</td>
                                    </tr>
                                }
                            })
                            .collect_view();

                        view! {
                            <div data-testid="governance-dashboard">
                                <p class="muted" data-testid="governance-generated-on">
                                    {format!(
                                        "Generated on {generated_on} from {source}"
                                    )}
                                </p>
                                {(!unmeasured.is_empty()).then(|| view! {
                                    <p class="muted" data-testid="governance-unmeasured">{unmeasured.clone()}</p>
                                })}
                                {tiles}
                                <div class="grid two">
                                    <section class="panel" data-testid="governance-bodies-panel">
                                        <div class="panel-head">
                                            <h2>"Governance bodies"</h2>
                                            <span class="badge">{body_count}</span>
                                        </div>
                                        <div class="panel-body">
                                            {if !has_bodies {
                                                view! { <Empty message="No governance bodies in this tenant.".to_owned()/> }.into_any()
                                            } else {
                                                view! {
                                                    <table class="table" data-testid="governance-bodies-table">
                                                        <thead>
                                                            <tr>
                                                                <th>"Key"</th>
                                                                <th>"Name"</th>
                                                                <th>"Kind"</th>
                                                                <th>"Status"</th>
                                                                <th>"Charter"</th>
                                                                <th>"Commissioning authority"</th>
                                                                <th>"Version"</th>
                                                                <th>"Actions"</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>{body_rows}</tbody>
                                                    </table>
                                                }.into_any()
                                            }}
                                        </div>
                                    </section>
                                    <section class="panel" data-testid="governance-board-decisions-panel">
                                        <div class="panel-head"><h2>"Recent board decisions"</h2></div>
                                        <div class="panel-body">
                                            {if !has_boards {
                                                view! { <Empty message="No board decisions recorded.".to_owned()/> }.into_any()
                                            } else {
                                                view! {
                                                    <table class="table">
                                                        <thead>
                                                            <tr>
                                                                <th>"Gate"</th>
                                                                <th>"Status"</th>
                                                                <th>"Required"</th>
                                                                <th>"Decisions"</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>{board_rows}</tbody>
                                                    </table>
                                                }.into_any()
                                            }}
                                        </div>
                                    </section>
                                </div>
                                <div class="grid two">
                                    <section class="panel" data-testid="governance-pending-approvals-panel">
                                        <div class="panel-head"><h2>"Pending approvals"</h2></div>
                                        <div class="panel-body">
                                            {if !has_pending {
                                                view! { <Empty message="No pending approvals.".to_owned()/> }.into_any()
                                            } else {
                                                view! {
                                                    <table class="table">
                                                        <thead>
                                                            <tr>
                                                                <th>"Gate"</th>
                                                                <th>"Kind"</th>
                                                                <th>"Description"</th>
                                                                <th>"Requested by"</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>{pending_rows}</tbody>
                                                    </table>
                                                }.into_any()
                                            }}
                                        </div>
                                    </section>
                                    <section class="panel" data-testid="governance-raci-panel">
                                        <div class="panel-head"><h2>"RACI gaps"</h2></div>
                                        <div class="panel-body">
                                            {if !has_gaps {
                                                view! { <Empty message="No RACI gaps.".to_owned()/> }.into_any()
                                            } else {
                                                view! {
                                                    <table class="table">
                                                        <thead>
                                                            <tr>
                                                                <th>"Subject kind"</th>
                                                                <th>"Subject"</th>
                                                                <th>"Letters"</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>{gap_rows}</tbody>
                                                    </table>
                                                }.into_any()
                                            }}
                                        </div>
                                    </section>
                                </div>
                                {move || match body_row.get() {
                                    Some(row) => {
                                        let close = close_body.clone();
                                        let save = submit_body.clone();
                                        let active = text(&row, "status") == "active";
                                        view! {
                                            <section class="panel" data-testid="governance-body-panel">
                                                <div class="panel-head">
                                                    <h2>{format!("Edit governance body — {}", dash(&row, "key"))}</h2>
                                                    <button class="btn small" on:click=move |_| close.run(())>"Close"</button>
                                                </div>
                                                <div class="panel-body">
                                                    {active.then(|| view! {
                                                        <p class="muted" data-testid="governance-body-active-note">
                                                            "This body is active: its charter, members and decision limits are fixed by the board's commissioning decision and are read-only here. Only the name, commissioning authority, forum type and a status transition may change."
                                                        </p>
                                                    })}
                                                    <label class="field">
                                                        <span>"Charter"</span>
                                                        <textarea
                                                            rows="3"
                                                            data-testid="governance-body-charter"
                                                            disabled=active
                                                            prop:value=move || body_charter.get()
                                                            on:input=move |event| body_charter.set(event_target_value(&event))
                                                        ></textarea>
                                                    </label>
                                                    <label class="field">
                                                        <span>"Status"</span>
                                                        <input
                                                            class="input"
                                                            data-testid="governance-body-status"
                                                            prop:value=move || body_status.get()
                                                            on:input=move |event| body_status.set(event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label class="field">
                                                        <span>"Members (JSON)"</span>
                                                        <textarea
                                                            rows="2"
                                                            data-testid="governance-body-members"
                                                            disabled=active
                                                            prop:value=move || body_members.get()
                                                            on:input=move |event| body_members.set(event_target_value(&event))
                                                        ></textarea>
                                                    </label>
                                                    <label class="field">
                                                        <span>"Decision limits (JSON)"</span>
                                                        <textarea
                                                            rows="2"
                                                            data-testid="governance-body-limits"
                                                            disabled=active
                                                            prop:value=move || body_limits.get()
                                                            on:input=move |event| body_limits.set(event_target_value(&event))
                                                        ></textarea>
                                                    </label>
                                                    <div class="row">
                                                        <button
                                                            class="btn primary"
                                                            data-testid="governance-body-submit"
                                                            on:click=move |_| save.run(())
                                                        >
                                                            "Save body"
                                                        </button>
                                                    </div>
                                                    {move || body_error.get().map(|message| view! {
                                                        <p class="notice" role="alert" data-testid="governance-body-error">{message}</p>
                                                    })}
                                                </div>
                                            </section>
                                        }.into_any()
                                    }
                                    None => view! { <span hidden=true></span> }.into_any(),
                                }}
                            </div>
                        }.into_any()
                    }
                }
            }}

            {move || {
                if !ctx.has_action("compliance.dashboard") {
                    return view! {
                        <p class="muted" role="note" data-testid="compliance-permission-absent">
                            "compliance.dashboard is not in this role's manifest, so the compliance posture is unavailable to your role."
                        </p>
                    }.into_any();
                }
                if scope_choice(&mode.get(), &programme_id.get(), &project_id.get()).is_none() {
                    return view! { <span hidden=true></span> }.into_any();
                }
                match compliance.get() {
                    None => view! {
                        <p class="muted" data-testid="compliance-dashboard-loading">"Reading the compliance dashboard…"</p>
                    }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="panel problem" role="alert" data-testid="compliance-dashboard-error">
                            <h2>"Compliance dashboard unavailable"</h2>
                            <p>{error}</p>
                        </div>
                    }.into_any(),
                    Some(Ok(data)) => {
                        let obligations = data.get("obligations").cloned().unwrap_or(Value::Null);
                        let controls = data.get("controls").cloned().unwrap_or(Value::Null);
                        let findings = data.get("findings").cloned().unwrap_or(Value::Null);
                        let capa = data.get("capa").cloned().unwrap_or(Value::Null);
                        let assessments = data.get("assessments").cloned().unwrap_or(Value::Null);
                        let generated_on = dash(&data, "generated_on");
                        let unmeasured = unmeasured_text(&data);
                        let exceptions_section = data.get("exceptions").cloned().unwrap_or(Value::Null);
                        let tests_summary = map_summary(data.get("tests_by_result"));
                        let severity_summary = map_summary(findings.get("by_severity"));
                        let status_summary = map_summary(findings.get("by_status"));
                        let capa_summary = map_summary(capa.get("by_status"));
                        view! {
                            <div data-testid="compliance-dashboard">
                                <p class="muted" data-testid="compliance-generated-on">
                                    {format!("Generated on {generated_on}")}
                                </p>
                                {(!unmeasured.is_empty()).then(|| view! {
                                    <p class="muted" data-testid="compliance-unmeasured">{unmeasured.clone()}</p>
                                })}
                                <div class="tiles" data-testid="compliance-tiles">
                                    <Tile
                                        label="Obligation coverage".to_owned()
                                        value=coverage_text(data.get("obligations"))
                                        detail=format!("live: {}", count_text(&obligations, "live"))
                                    />
                                    <Tile
                                        label="Control coverage".to_owned()
                                        value=coverage_text(data.get("controls"))
                                        detail=format!("total: {}", count_text(&controls, "total"))
                                    />
                                    <Tile
                                        label="Findings live".to_owned()
                                        value=count_text(&findings, "live")
                                        detail=format!("overdue: {}", count_text(&findings, "overdue"))
                                    />
                                    <Tile
                                        label="CAPA overdue".to_owned()
                                        value=count_text(&capa, "overdue")
                                        detail=format!("live: {}", count_text(&capa, "live"))
                                    />
                                    <Tile
                                        label="Assessments in progress".to_owned()
                                        value=count_text(&assessments, "in_progress")
                                        detail=format!("overdue: {}", count_text(&assessments, "overdue"))
                                    />
                                    <Tile
                                        label="Exceptions expiring".to_owned()
                                        value=count_text(&exceptions_section, "expiring")
                                        detail=format!("active: {}", count_text(&exceptions_section, "active"))
                                    />
                                </div>
                                <section class="panel" data-testid="compliance-posture-detail">
                                    <div class="panel-head"><h2>"Compliance posture"</h2></div>
                                    <div class="panel-body">
                                        <p data-testid="compliance-tests-by-result">
                                            {"Tests by result: "}{tests_summary}
                                        </p>
                                        <p data-testid="compliance-findings-by-severity">
                                            {"Findings by severity: "}{severity_summary}
                                        </p>
                                        <p data-testid="compliance-findings-by-status">
                                            {"Findings by status: "}{status_summary}
                                        </p>
                                        <p data-testid="compliance-capa-by-status">
                                            {"CAPA by status: "}{capa_summary}
                                        </p>
                                    </div>
                                </section>
                            </div>
                        }.into_any()
                    }
                }
            }}
        </div>
    }
}

// ── Policies ─────────────────────────────────────────────────────────────────────────────

#[component]
fn PoliciesTab(refresh: RwSignal<u32>, notice: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

    let policies = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let granted = ctx.has_action("governance.policies_list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            invoke_verbatim(ctx, "governance.policies_list", json!({}), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    let selected = RwSignal::new(Option::<Value>::None);
    let review_at = RwSignal::new(String::new());
    let review_owner = RwSignal::new(String::new());
    let review_note = RwSignal::new(String::new());
    let review_error = RwSignal::new(Option::<String>::None);

    let open_review = Callback::new(move |row: Value| {
        review_at.set(text(&row, "review_at"));
        review_owner.set(text(&row, "owner"));
        review_note.set(text(&row, "note"));
        review_error.set(None);
        selected.set(Some(row));
    });

    let submit_review = Callback::new(move |_: ()| {
        let Some(row) = selected.get_untracked() else {
            return;
        };
        let kind = text(&row, "kind");
        let key = text(&row, "key");
        if kind.is_empty() || key.is_empty() {
            review_error.set(Some("The policy row has no kind or key.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        let mut input = Map::new();
        input.insert("kind".to_owned(), json!(kind));
        input.insert("key".to_owned(), json!(key));
        let date = review_at.get_untracked().trim().to_owned();
        if !date.is_empty() {
            input.insert("review_at".to_owned(), json!(date));
        }
        let owner = review_owner.get_untracked().trim().to_owned();
        if !owner.is_empty() {
            input.insert("owner".to_owned(), json!(owner));
        }
        let note = review_note.get_untracked().trim().to_owned();
        if !note.is_empty() {
            input.insert("note".to_owned(), json!(note));
        }
        review_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "governance.policies_set_review",
                Value::Object(input),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Policy review date set.".to_owned()));
                    selected.set(None);
                    refresh.update(|count| *count += 1);
                }
                Err(message) => review_error.set(Some(message)),
            }
        });
    });

    let close_review = Callback::new(move |_: ()| {
        selected.set(None);
        review_error.set(None);
    });

    view! {
        <div data-testid="governance-policies">
            {move || {
                if !ctx.has_action("governance.policies_list") {
                    return view! {
                        <p class="muted" role="note" data-testid="policies-permission-absent">
                            "governance.policies_list is not in this role's manifest, so the policy register is unavailable to your role."
                        </p>
                    }.into_any();
                }
                match policies.get() {
                    None => view! { <p class="muted" data-testid="policies-loading">"Reading policies…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="panel problem" role="alert" data-testid="policies-error">
                            <h2>"Policies unavailable"</h2>
                            <p>{error}</p>
                        </div>
                    }.into_any(),
                    Some(Ok(data)) => {
                        let rows = items(&data);
                        let due_count = rows
                            .iter()
                            .filter(|row| row.get("review_due").and_then(Value::as_bool).unwrap_or(false))
                            .count();
                        let has_rows = !rows.is_empty();
                        let open_cb = open_review.clone();
                        let can_write = ctx.has_action("governance.policies_set_review");
                        let row_views = rows
                            .into_iter()
                            .map(|row| {
                                let row_id = text(&row, "id");
                                let kind = dash(&row, "kind");
                                let key = dash(&row, "key");
                                let name = dash(&row, "name");
                                let status_value = dash(&row, "status");
                                let owner = dash(&row, "owner");
                                let review = dash(&row, "review_at");
                                let review_due = row
                                    .get("review_due")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false);
                                let version = value_i64(&row, "version")
                                    .map(|value| value.to_string())
                                    .unwrap_or_else(|| "—".to_owned());
                                let click_row = row.clone();
                                let open_cb = open_cb.clone();
                                view! {
                                    <tr
                                        data-testid="policy-row"
                                        data-id=row_id.clone()
                                        data-key=key.clone()
                                        data-review-due=review_due.to_string()
                                    >
                                        <td class="mono">{kind}</td>
                                        <td class="mono">{key.clone()}</td>
                                        <td>{name}</td>
                                        <td><StatusPill status=status_value.clone()/></td>
                                        <td>{owner}</td>
                                        <td>{review}</td>
                                        <td data-testid="policy-review-due">
                                            {if review_due { "review due" } else { "current" }}
                                        </td>
                                        <td class="mono">{version}</td>
                                        <td>
                                            <button
                                                class="btn small"
                                                data-testid="policy-set-review"
                                                disabled=!can_write
                                                on:click=move |_| open_cb.run(click_row.clone())
                                            >
                                                "Set review"
                                            </button>
                                        </td>
                                    </tr>
                                }
                            })
                            .collect_view();
                        view! {
                            <div data-testid="policies-panel">
                                <p class="muted" data-testid="policy-review-summary">
                                    {format!("{due_count} policy row(s) due for review")}
                                </p>
                                {if !has_rows {
                                    view! { <Empty message="No policy rows in this tenant.".to_owned()/> }.into_any()
                                } else {
                                    view! {
                                        <section class="panel">
                                            <div class="panel-head">
                                                <h2>"Policies"</h2>
                                            </div>
                                            <div class="panel-body">
                                                <table class="table" data-testid="policies-table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Kind"</th>
                                                            <th>"Key"</th>
                                                            <th>"Name"</th>
                                                            <th>"Status"</th>
                                                            <th>"Owner"</th>
                                                            <th>"Review at"</th>
                                                            <th>"Due"</th>
                                                            <th>"Version"</th>
                                                            <th>"Actions"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>{row_views}</tbody>
                                                </table>
                                            </div>
                                        </section>
                                    }.into_any()
                                }}
                            </div>
                        }.into_any()
                    }
                }
            }}

            {move || match selected.get() {
                Some(row) => {
                    let close = close_review.clone();
                    let save = submit_review.clone();
                    view! {
                        <section class="panel" data-testid="policy-review-panel">
                            <div class="panel-head">
                                <h2>{format!("Set policy review — {}:{}", dash(&row, "kind"), dash(&row, "key"))}</h2>
                                <button class="btn small" on:click=move |_| close.run(())>"Close"</button>
                            </div>
                            <div class="panel-body">
                                <label class="field">
                                    <span>"Review at (YYYY-MM-DD)"</span>
                                    <input
                                        class="input"
                                        type="date"
                                        data-testid="policy-review-at"
                                        prop:value=move || review_at.get()
                                        on:input=move |event| review_at.set(event_target_value(&event))
                                    />
                                </label>
                                <label class="field">
                                    <span>"Owner"</span>
                                    <input
                                        class="input"
                                        data-testid="policy-review-owner"
                                        prop:value=move || review_owner.get()
                                        on:input=move |event| review_owner.set(event_target_value(&event))
                                    />
                                </label>
                                <label class="field">
                                    <span>"Note"</span>
                                    <input
                                        class="input"
                                        data-testid="policy-review-note"
                                        prop:value=move || review_note.get()
                                        on:input=move |event| review_note.set(event_target_value(&event))
                                    />
                                </label>
                                <div class="row">
                                    <button
                                        class="btn primary"
                                        data-testid="policy-review-submit"
                                        on:click=move |_| save.run(())
                                    >
                                        "Save review date"
                                    </button>
                                </div>
                                {move || review_error.get().map(|message| view! {
                                    <p class="notice" role="alert" data-testid="policy-review-error">{message}</p>
                                })}
                            </div>
                        </section>
                    }.into_any()
                }
                None => view! { <span hidden=true></span> }.into_any(),
            }}
        </div>
    }
}

// ── Compliance register ──────────────────────────────────────────────────────────────────

#[component]
fn RegisterTab(
    mode: RwSignal<String>,
    programme_id: RwSignal<String>,
    project_id: RwSignal<String>,
    refresh: RwSignal<u32>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let me_id = current_user_id(ctx);

    let obligations = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let m = mode.get();
        let p = programme_id.get();
        let pr = project_id.get();
        let granted = ctx.has_action("compliance.obligations_list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            let input = scope_filter_input(&m, &p, &pr);
            invoke_verbatim(ctx, "compliance.obligations_list", input, None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    let controls = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let granted = ctx.has_action("compliance.controls_list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            invoke_verbatim(ctx, "compliance.controls_list", json!({}), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    // Obligation form.
    let ob_framework = RwSignal::new(String::new());
    let ob_clause = RwSignal::new(String::new());
    let ob_source_ref = RwSignal::new(String::new());
    let ob_title = RwSignal::new(String::new());
    let ob_statement = RwSignal::new(String::new());
    let ob_owner = RwSignal::new(me_id.clone());
    let ob_review_at = RwSignal::new(date_after_days(90));
    let ob_error = RwSignal::new(Option::<String>::None);

    let submit_obligation = Callback::new(move |_: ()| {
        let mut input = Map::new();
        for (key, value) in [
            ("framework", ob_framework.get_untracked().trim().to_owned()),
            ("clause", ob_clause.get_untracked().trim().to_owned()),
            (
                "source_ref",
                ob_source_ref.get_untracked().trim().to_owned(),
            ),
            ("title", ob_title.get_untracked().trim().to_owned()),
            ("statement", ob_statement.get_untracked().trim().to_owned()),
            ("owner_user_id", ob_owner.get_untracked().trim().to_owned()),
            ("review_at", ob_review_at.get_untracked().trim().to_owned()),
        ] {
            if !value.is_empty() {
                input.insert(key.to_owned(), json!(value));
            }
        }
        let scope = scope_filter_input(
            &mode.get_untracked(),
            &programme_id.get_untracked(),
            &project_id.get_untracked(),
        );
        if let Some(map) = scope.as_object() {
            for (key, value) in map {
                if !input.contains_key(key) {
                    input.insert(key.clone(), value.clone());
                }
            }
        }
        ob_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.obligations_create",
                Value::Object(input),
                None,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Obligation created.".to_owned()));
                    ob_framework.set(String::new());
                    ob_clause.set(String::new());
                    ob_source_ref.set(String::new());
                    ob_title.set(String::new());
                    ob_statement.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => ob_error.set(Some(message)),
            }
        });
    });

    // Control form.
    let ct_title = RwSignal::new(String::new());
    let ct_description = RwSignal::new(String::new());
    let ct_owner = RwSignal::new(me_id);
    let ct_frequency = RwSignal::new(String::new());
    let ct_notes = RwSignal::new(String::new());
    let ct_evidence = RwSignal::new(String::new());
    let ct_error = RwSignal::new(Option::<String>::None);

    let submit_control = Callback::new(move |_: ()| {
        let mut input = Map::new();
        for (key, value) in [
            ("title", ct_title.get_untracked().trim().to_owned()),
            (
                "description",
                ct_description.get_untracked().trim().to_owned(),
            ),
            ("owner_user_id", ct_owner.get_untracked().trim().to_owned()),
            (
                "test_frequency",
                ct_frequency.get_untracked().trim().to_owned(),
            ),
            (
                "implementation_notes",
                ct_notes.get_untracked().trim().to_owned(),
            ),
        ] {
            if !value.is_empty() {
                input.insert(key.to_owned(), json!(value));
            }
        }
        let evidence_raw = ct_evidence.get_untracked().trim().to_owned();
        if !evidence_raw.is_empty() {
            match serde_json::from_str::<Value>(&evidence_raw) {
                Ok(value) => {
                    input.insert("evidence".to_owned(), value);
                }
                Err(_) => {
                    ct_error.set(Some(
                        "evidence must be valid JSON (for example [{\"ref\":\"…\"}]).".to_owned(),
                    ));
                    return;
                }
            }
        }
        ct_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.controls_create",
                Value::Object(input),
                None,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Control created.".to_owned()));
                    ct_title.set(String::new());
                    ct_description.set(String::new());
                    ct_frequency.set(String::new());
                    ct_notes.set(String::new());
                    ct_evidence.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => ct_error.set(Some(message)),
            }
        });
    });

    // Control ↔ obligation link form.
    let link_control_id = RwSignal::new(String::new());
    let link_obligation_id = RwSignal::new(String::new());
    let link_error = RwSignal::new(Option::<String>::None);

    let submit_link = Callback::new(move |_: ()| {
        let control_id = link_control_id.get_untracked();
        let obligation_id = link_obligation_id.get_untracked();
        if control_id.trim().is_empty() || obligation_id.trim().is_empty() {
            link_error.set(Some(
                "Choose a control and an obligation to link.".to_owned(),
            ));
            return;
        }
        let input = json!({
            "control_id": control_id,
            "obligation_id": obligation_id,
        });
        link_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(ctx, "compliance.controls_link", input, None).await {
                Ok(_) => {
                    notice.set(Some("Control linked to obligation.".to_owned()));
                    refresh.update(|count| *count += 1);
                }
                Err(message) => link_error.set(Some(message)),
            }
        });
    });

    let can_create_obligation = ctx.has_action("compliance.obligations_create");
    let can_create_control = ctx.has_action("compliance.controls_create");
    let can_link = ctx.has_action("compliance.controls_link");

    view! {
        <div data-testid="governance-register">
            <div class="grid two">
                <section class="panel" data-testid="obligation-create-panel">
                    <div class="panel-head"><h2>"New obligation"</h2></div>
                    <div class="panel-body" data-testid="obligation-create-form">
                        {if !can_create_obligation {
                            view! {
                                <p class="muted" data-testid="obligation-create-unavailable">
                                    "compliance.obligations_create is not in this role's manifest, so an obligation cannot be created here."
                                </p>
                            }.into_any()
                        } else {
                            view! { <span hidden=true></span> }.into_any()
                        }}
                        <label class="field">
                            <span>"Framework"</span>
                            <input
                                class="input"
                                data-testid="obligation-create-framework"
                                placeholder="ISO 27001"
                                prop:value=move || ob_framework.get()
                                on:input=move |event| ob_framework.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Clause"</span>
                            <input
                                class="input mono"
                                data-testid="obligation-create-clause"
                                placeholder="A.5.1"
                                prop:value=move || ob_clause.get()
                                on:input=move |event| ob_clause.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Source reference"</span>
                            <input
                                class="input mono"
                                data-testid="obligation-create-source-ref"
                                placeholder="iso27001:2022:A.5.1"
                                prop:value=move || ob_source_ref.get()
                                on:input=move |event| ob_source_ref.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Title"</span>
                            <input
                                class="input"
                                data-testid="obligation-create-title"
                                prop:value=move || ob_title.get()
                                on:input=move |event| ob_title.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Statement"</span>
                            <textarea
                                rows="2"
                                data-testid="obligation-create-statement"
                                prop:value=move || ob_statement.get()
                                on:input=move |event| ob_statement.set(event_target_value(&event))
                            ></textarea>
                        </label>
                        <label class="field">
                            <span>"Owner user id"</span>
                            <input
                                class="input mono"
                                data-testid="obligation-create-owner"
                                prop:value=move || ob_owner.get()
                                on:input=move |event| ob_owner.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Review at"</span>
                            <input
                                class="input"
                                type="date"
                                data-testid="obligation-create-review-at"
                                prop:value=move || ob_review_at.get()
                                on:input=move |event| ob_review_at.set(event_target_value(&event))
                            />
                        </label>
                        <div class="row">
                            <button
                                class="btn primary"
                                data-testid="obligation-create-submit"
                                disabled=!can_create_obligation
                                on:click=move |_| submit_obligation.run(())
                            >
                                "Create obligation"
                            </button>
                        </div>
                        {move || ob_error.get().map(|message| view! {
                            <p class="notice" role="alert" data-testid="obligation-create-error">{message}</p>
                        })}
                    </div>
                </section>

                <section class="panel" data-testid="control-create-panel">
                    <div class="panel-head"><h2>"New control"</h2></div>
                    <div class="panel-body" data-testid="control-create-form">
                        {if !can_create_control {
                            view! {
                                <p class="muted" data-testid="control-create-unavailable">
                                    "compliance.controls_create is not in this role's manifest, so a control cannot be created here."
                                </p>
                            }.into_any()
                        } else {
                            view! { <span hidden=true></span> }.into_any()
                        }}
                        <label class="field">
                            <span>"Title"</span>
                            <input
                                class="input"
                                data-testid="control-create-title"
                                prop:value=move || ct_title.get()
                                on:input=move |event| ct_title.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Description"</span>
                            <textarea
                                rows="2"
                                data-testid="control-create-description"
                                prop:value=move || ct_description.get()
                                on:input=move |event| ct_description.set(event_target_value(&event))
                            ></textarea>
                        </label>
                        <label class="field">
                            <span>"Owner user id"</span>
                            <input
                                class="input mono"
                                data-testid="control-create-owner"
                                prop:value=move || ct_owner.get()
                                on:input=move |event| ct_owner.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Test frequency"</span>
                            <input
                                class="input"
                                data-testid="control-create-frequency"
                                placeholder="quarterly"
                                prop:value=move || ct_frequency.get()
                                on:input=move |event| ct_frequency.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Implementation notes"</span>
                            <textarea
                                rows="2"
                                data-testid="control-create-notes"
                                prop:value=move || ct_notes.get()
                                on:input=move |event| ct_notes.set(event_target_value(&event))
                            ></textarea>
                        </label>
                        <label class="field">
                            <span>"Evidence (JSON, optional)"</span>
                            <textarea
                                rows="2"
                                data-testid="control-create-evidence"
                                placeholder="[{\"ref\": \"evidence/access-review\"}]"
                                prop:value=move || ct_evidence.get()
                                on:input=move |event| ct_evidence.set(event_target_value(&event))
                            ></textarea>
                        </label>
                        <div class="row">
                            <button
                                class="btn primary"
                                data-testid="control-create-submit"
                                disabled=!can_create_control
                                on:click=move |_| submit_control.run(())
                            >
                                "Create control"
                            </button>
                        </div>
                        {move || ct_error.get().map(|message| view! {
                            <p class="notice" role="alert" data-testid="control-create-error">{message}</p>
                        })}
                    </div>
                </section>
            </div>

            <section class="panel" data-testid="control-link-panel">
                <div class="panel-head"><h2>"Map control to obligation"</h2></div>
                <div class="panel-body" data-testid="control-link-form">
                    <div class="row">
                        <label class="field">
                            <span>"Obligation"</span>
                            <select
                                data-testid="control-link-obligation"
                                on:change=move |event| link_obligation_id.set(event_target_value(&event))
                            >
                                <option value="">"Choose an obligation…"</option>
                                {move || match obligations.get() {
                                    Some(Ok(data)) => items(&data)
                                        .into_iter()
                                        .map(|row| {
                                            let id = text(&row, "id");
                                            let id_for_selected = id.clone();
                                            let label = format!(
                                                "{} {} · {}",
                                                dash(&row, "framework"),
                                                dash(&row, "clause"),
                                                dash(&row, "title")
                                            );
                                            view! {
                                                <option
                                                    value=id
                                                    selected=move || link_obligation_id.get() == id_for_selected
                                                >
                                                    {label}
                                                </option>
                                            }
                                        })
                                        .collect_view()
                                        .into_any(),
                                    Some(Err(error)) => view! {
                                        <option value="" disabled=move || true>
                                            {format!("Obligations unavailable: {error}")}
                                        </option>
                                    }.into_any(),
                                    None => view! {
                                        <option value="" disabled=move || true>"Loading obligations…"</option>
                                    }.into_any(),
                                }}
                            </select>
                        </label>
                        <label class="field">
                            <span>"Control"</span>
                            <select
                                data-testid="control-link-control"
                                on:change=move |event| link_control_id.set(event_target_value(&event))
                            >
                                <option value="">"Choose a control…"</option>
                                {move || match controls.get() {
                                    Some(Ok(data)) => items(&data)
                                        .into_iter()
                                        .map(|row| {
                                            let id = text(&row, "id");
                                            let id_for_selected = id.clone();
                                            let label = dash(&row, "title");
                                            view! {
                                                <option
                                                    value=id
                                                    selected=move || link_control_id.get() == id_for_selected
                                                >
                                                    {label}
                                                </option>
                                            }
                                        })
                                        .collect_view()
                                        .into_any(),
                                    Some(Err(error)) => view! {
                                        <option value="" disabled=move || true>
                                            {format!("Controls unavailable: {error}")}
                                        </option>
                                    }.into_any(),
                                    None => view! {
                                        <option value="" disabled=move || true>"Loading controls…"</option>
                                    }.into_any(),
                                }}
                            </select>
                        </label>
                        <button
                            class="btn primary"
                            data-testid="control-link-submit"
                            disabled=!can_link
                            on:click=move |_| submit_link.run(())
                        >
                            "Link control"
                        </button>
                    </div>
                    {move || link_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="control-link-error">{message}</p>
                    })}
                </div>
            </section>

            <section class="panel" data-testid="obligations-panel">
                <div class="panel-head"><h2>"Obligations"</h2></div>
                <div class="panel-body">
                    {move || match obligations.get() {
                        None => view! { <p class="muted" data-testid="obligations-loading">"Reading obligations…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <div class="panel problem" role="alert" data-testid="obligations-error">
                                <h2>"Obligations unavailable"</h2>
                                <p>{error}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(data)) => {
                            let rows = items(&data);
                            if rows.is_empty() {
                                return view! { <Empty message="No obligations in this scope.".to_owned()/> }.into_any();
                            }
                            let row_views = rows
                                .into_iter()
                                .map(|row| {
                                    let row_id = text(&row, "id");
                                    let framework = dash(&row, "framework");
                                    let clause = dash(&row, "clause");
                                    let title = dash(&row, "title");
                                    let owner = owner_label(&row);
                                    let review = dash(&row, "review_at");
                                    let status_value = dash(&row, "status");
                                    let mapped = row
                                        .get("control_ids")
                                        .and_then(Value::as_array)
                                        .map(|ids| ids.len())
                                        .unwrap_or(0)
                                        .to_string();
                                    view! {
                                        <tr
                                            data-testid="obligation-row"
                                            data-id=row_id.clone()
                                            data-controls=mapped.clone()
                                        >
                                            <td class="mono">{format!("{framework} {clause}")}</td>
                                            <td>{title}</td>
                                            <td>{owner}</td>
                                            <td>{review}</td>
                                            <td><StatusPill status=status_value.clone()/></td>
                                            <td data-testid="obligation-mapped-controls">{mapped.clone()}</td>
                                        </tr>
                                    }
                                })
                                .collect_view();
                            view! {
                                <table class="table" data-testid="obligations-table">
                                    <thead>
                                        <tr>
                                            <th>"Framework / clause"</th>
                                            <th>"Title"</th>
                                            <th>"Owner"</th>
                                            <th>"Review at"</th>
                                            <th>"Status"</th>
                                            <th>"Controls"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{row_views}</tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
            </section>

            <section class="panel" data-testid="controls-panel">
                <div class="panel-head"><h2>"Controls"</h2></div>
                <div class="panel-body">
                    {move || match controls.get() {
                        None => view! { <p class="muted" data-testid="controls-loading">"Reading controls…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <div class="panel problem" role="alert" data-testid="controls-error">
                                <h2>"Controls unavailable"</h2>
                                <p>{error}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(data)) => {
                            let rows = items(&data);
                            if rows.is_empty() {
                                return view! { <Empty message="No controls registered.".to_owned()/> }.into_any();
                            }
                            let row_views = rows
                                .into_iter()
                                .map(|row| {
                                    let row_id = text(&row, "id");
                                    let title = dash(&row, "title");
                                    let owner = owner_label(&row);
                                    let frequency = dash(&row, "test_frequency");
                                    let status_value = dash(&row, "status");
                                    let mapped = row
                                        .get("obligation_ids")
                                        .and_then(Value::as_array)
                                        .map(|ids| ids.len())
                                        .unwrap_or(0)
                                        .to_string();
                                    view! {
                                        <tr
                                            data-testid="control-row"
                                            data-id=row_id.clone()
                                            data-obligations=mapped.clone()
                                        >
                                            <td>{title}</td>
                                            <td>{owner}</td>
                                            <td>{frequency}</td>
                                            <td><StatusPill status=status_value.clone()/></td>
                                            <td data-testid="control-mapped-obligations">{mapped.clone()}</td>
                                        </tr>
                                    }
                                })
                                .collect_view();
                            view! {
                                <table class="table" data-testid="controls-table">
                                    <thead>
                                        <tr>
                                            <th>"Title"</th>
                                            <th>"Owner"</th>
                                            <th>"Test frequency"</th>
                                            <th>"Status"</th>
                                            <th>"Obligations"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{row_views}</tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
            </section>
        </div>
    }
}

// ── Assessments ──────────────────────────────────────────────────────────────────────────

#[component]
fn AssessmentsTab(
    mode: RwSignal<String>,
    programme_id: RwSignal<String>,
    project_id: RwSignal<String>,
    refresh: RwSignal<u32>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

    let controls = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let granted = ctx.has_action("compliance.controls_list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            invoke_verbatim(ctx, "compliance.controls_list", json!({}), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    let assessments = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let m = mode.get();
        let p = programme_id.get();
        let pr = project_id.get();
        let granted = ctx.has_action("compliance.assessments_list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            let input = scope_filter_input(&m, &p, &pr);
            invoke_verbatim(ctx, "compliance.assessments_list", input, None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    let period_start = RwSignal::new(today_string());
    let period_end = RwSignal::new(date_after_days(90));
    let criteria = RwSignal::new(String::new());
    let start_error = RwSignal::new(Option::<String>::None);

    let submit_start = Callback::new(move |_: ()| {
        let mut input = Map::new();
        let scope = scope_filter_input(
            &mode.get_untracked(),
            &programme_id.get_untracked(),
            &project_id.get_untracked(),
        );
        if let Some(map) = scope.as_object() {
            for (key, value) in map {
                input.insert(key.clone(), value.clone());
            }
        }
        for (key, value) in [
            (
                "period_start",
                period_start.get_untracked().trim().to_owned(),
            ),
            ("period_end", period_end.get_untracked().trim().to_owned()),
            ("criteria", criteria.get_untracked().trim().to_owned()),
        ] {
            if !value.is_empty() {
                input.insert(key.to_owned(), json!(value));
            }
        }
        start_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.assessments_start",
                Value::Object(input),
                None,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Assessment started.".to_owned()));
                    criteria.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => start_error.set(Some(message)),
            }
        });
    });

    let test_assessment_id = RwSignal::new(String::new());
    let test_control_id = RwSignal::new(String::new());
    let test_result = RwSignal::new("pass".to_owned());
    let test_evidence_ref = RwSignal::new(String::new());
    let test_evidence_notes = RwSignal::new(String::new());
    let test_error = RwSignal::new(Option::<String>::None);

    let submit_test = Callback::new(move |_: ()| {
        let assessment_id = test_assessment_id.get_untracked();
        let control_id = test_control_id.get_untracked();
        if assessment_id.trim().is_empty() || control_id.trim().is_empty() {
            test_error.set(Some(
                "Choose an assessment and a control to test.".to_owned(),
            ));
            return;
        }
        let input = json!({
            "assessment_id": assessment_id,
            "control_id": control_id,
            "result": test_result.get_untracked(),
            "evidence_ref": test_evidence_ref.get_untracked().trim(),
            "evidence_notes": test_evidence_notes.get_untracked().trim(),
        });
        test_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(ctx, "compliance.assessments_record_test", input, None).await {
                Ok(_) => {
                    notice.set(Some("Control test recorded.".to_owned()));
                    test_evidence_ref.set(String::new());
                    test_evidence_notes.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => test_error.set(Some(message)),
            }
        });
    });

    let complete_error = RwSignal::new(Option::<String>::None);
    let complete_assessment = Callback::new(move |row: Value| {
        let id = text(&row, "id");
        if id.is_empty() {
            complete_error.set(Some("The assessment row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        complete_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.assessments_complete",
                json!({ "id": id }),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Assessment completed.".to_owned()));
                    refresh.update(|count| *count += 1);
                }
                Err(message) => complete_error.set(Some(message)),
            }
        });
    });

    let can_start = ctx.has_action("compliance.assessments_start");
    let can_record = ctx.has_action("compliance.assessments_record_test");
    let can_complete = ctx.has_action("compliance.assessments_complete");

    view! {
        <div data-testid="governance-assessments">
            <section class="panel" data-testid="assessment-start-panel">
                <div class="panel-head"><h2>"Start assessment"</h2></div>
                <div class="panel-body" data-testid="assessment-start-form">
                    <div class="row">
                        <label class="field">
                            <span>"Period start"</span>
                            <input
                                class="input"
                                type="date"
                                data-testid="assessment-start-period-start"
                                prop:value=move || period_start.get()
                                on:input=move |event| period_start.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Period end"</span>
                            <input
                                class="input"
                                type="date"
                                data-testid="assessment-start-period-end"
                                prop:value=move || period_end.get()
                                on:input=move |event| period_end.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Criteria"</span>
                            <input
                                class="input"
                                data-testid="assessment-start-criteria"
                                placeholder="ISO 27001 internal assessment"
                                prop:value=move || criteria.get()
                                on:input=move |event| criteria.set(event_target_value(&event))
                            />
                        </label>
                        <button
                            class="btn primary"
                            data-testid="assessment-start-submit"
                            disabled=!can_start
                            on:click=move |_| submit_start.run(())
                        >
                            "Start assessment"
                        </button>
                    </div>
                    {move || start_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="assessment-start-error">{message}</p>
                    })}
                </div>
            </section>

            <section class="panel" data-testid="assessment-test-panel">
                <div class="panel-head"><h2>"Record control test"</h2></div>
                <div class="panel-body" data-testid="assessment-test-form">
                    <div class="row">
                        <label class="field">
                            <span>"Assessment"</span>
                            <select
                                data-testid="assessment-test-assessment"
                                on:change=move |event| test_assessment_id.set(event_target_value(&event))
                            >
                                <option value="">"Choose an assessment…"</option>
                                {move || match assessments.get() {
                                    Some(Ok(data)) => items(&data)
                                        .into_iter()
                                        .map(|row| {
                                            let id = text(&row, "id");
                                            let id_for_selected = id.clone();
                                            let label = format!(
                                                "{} · {} → {}",
                                                dash(&row, "status"),
                                                dash(&row, "period_start"),
                                                dash(&row, "period_end")
                                            );
                                            view! {
                                                <option
                                                    value=id
                                                    selected=move || test_assessment_id.get() == id_for_selected
                                                >
                                                    {label}
                                                </option>
                                            }
                                        })
                                        .collect_view()
                                        .into_any(),
                                    Some(Err(error)) => view! {
                                        <option value="" disabled=move || true>
                                            {format!("Assessments unavailable: {error}")}
                                        </option>
                                    }.into_any(),
                                    None => view! {
                                        <option value="" disabled=move || true>"Loading assessments…"</option>
                                    }.into_any(),
                                }}
                            </select>
                        </label>
                        <label class="field">
                            <span>"Control"</span>
                            <select
                                data-testid="assessment-test-control"
                                on:change=move |event| test_control_id.set(event_target_value(&event))
                            >
                                <option value="">"Choose a control…"</option>
                                {move || match controls.get() {
                                    Some(Ok(data)) => items(&data)
                                        .into_iter()
                                        .map(|row| {
                                            let id = text(&row, "id");
                                            let id_for_selected = id.clone();
                                            let label = dash(&row, "title");
                                            view! {
                                                <option
                                                    value=id
                                                    selected=move || test_control_id.get() == id_for_selected
                                                >
                                                    {label}
                                                </option>
                                            }
                                        })
                                        .collect_view()
                                        .into_any(),
                                    Some(Err(error)) => view! {
                                        <option value="" disabled=move || true>
                                            {format!("Controls unavailable: {error}")}
                                        </option>
                                    }.into_any(),
                                    None => view! {
                                        <option value="" disabled=move || true>"Loading controls…"</option>
                                    }.into_any(),
                                }}
                            </select>
                        </label>
                        <label class="field">
                            <span>"Result"</span>
                            <select
                                data-testid="assessment-test-result"
                                on:change=move |event| test_result.set(event_target_value(&event))
                            >
                                {["pass", "fail", "partial", "not_tested", "not_applicable", "unmeasured"]
                                    .into_iter()
                                    .map(|option| {
                                        let value = option.to_owned();
                                        let value_for_selected = value.clone();
                                        view! {
                                            <option
                                                value=value
                                                selected=move || test_result.get() == value_for_selected
                                            >
                                                {option.replace('_', " ")}
                                            </option>
                                        }
                                    })
                                    .collect_view()}
                            </select>
                        </label>
                    </div>
                    <div class="row">
                        <label class="field">
                            <span>"Evidence reference"</span>
                            <input
                                class="input mono"
                                data-testid="assessment-test-evidence-ref"
                                prop:value=move || test_evidence_ref.get()
                                on:input=move |event| test_evidence_ref.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Evidence notes"</span>
                            <input
                                class="input"
                                data-testid="assessment-test-evidence-notes"
                                prop:value=move || test_evidence_notes.get()
                                on:input=move |event| test_evidence_notes.set(event_target_value(&event))
                            />
                        </label>
                        <button
                            class="btn primary"
                            data-testid="assessment-test-submit"
                            disabled=!can_record
                            on:click=move |_| submit_test.run(())
                        >
                            "Record test"
                        </button>
                    </div>
                    {move || test_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="assessment-test-error">{message}</p>
                    })}
                    {move || complete_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="assessment-complete-error">{message}</p>
                    })}
                </div>
            </section>

            <section class="panel" data-testid="assessments-panel">
                <div class="panel-head"><h2>"Assessments"</h2></div>
                <div class="panel-body">
                    {move || match assessments.get() {
                        None => view! { <p class="muted" data-testid="assessments-loading">"Reading assessments…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <div class="panel problem" role="alert" data-testid="assessments-error">
                                <h2>"Assessments unavailable"</h2>
                                <p>{error}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(data)) => {
                            let rows = items(&data);
                            if rows.is_empty() {
                                return view! { <Empty message="No assessments in this scope.".to_owned()/> }.into_any();
                            }
                            let complete_cb = complete_assessment.clone();
                            let row_views = rows
                                .into_iter()
                                .map(|row| {
                                    let row_id = text(&row, "id");
                                    let status_value = dash(&row, "status");
                                    let criteria = dash(&row, "criteria");
                                    let period = format!(
                                        "{} → {}",
                                        dash(&row, "period_start"),
                                        dash(&row, "period_end")
                                    );
                                    let assessor = short_id(Some(text(&row, "assessor_user_id").as_str()));
                                    let tests = row
                                        .get("tests")
                                        .and_then(Value::as_array)
                                        .cloned()
                                        .unwrap_or_default();
                                    let test_count = tests.len().to_string();
                                    let has_tests = !tests.is_empty();
                                    let test_rows = tests
                                        .into_iter()
                                        .map(|test| {
                                            let control = short_id(Some(text(&test, "control_id").as_str()));
                                            let result = dash(&test, "result");
                                            let evidence = dash(&test, "evidence_ref");
                                            let tested_by = short_id(Some(text(&test, "tested_by").as_str()));
                                            view! {
                                                <tr data-testid="assessment-test-row">
                                                    <td class="mono">{control}</td>
                                                    <td><StatusPill status=result.clone()/></td>
                                                    <td>{evidence}</td>
                                                    <td>{tested_by}</td>
                                                </tr>
                                            }
                                        })
                                        .collect_view();
                                    let click_row = row.clone();
                                    let complete_cb = complete_cb.clone();
                                    let in_progress = status_value == "in_progress";
                                    view! {
                                        <tr
                                            data-testid="assessment-row"
                                            data-id=row_id.clone()
                                            data-status=status_value.clone()
                                        >
                                            <td><StatusPill status=status_value.clone()/></td>
                                            <td>{criteria}</td>
                                            <td>{period}</td>
                                            <td>{assessor}</td>
                                            <td data-testid="assessment-test-count">{test_count}</td>
                                            <td>
                                                <button
                                                    class="btn small"
                                                    data-testid="assessment-complete"
                                                    disabled=!(in_progress && can_complete)
                                                    on:click=move |_| complete_cb.run(click_row.clone())
                                                >
                                                    "Complete assessment"
                                                </button>
                                            </td>
                                            <td>
                                                {if !has_tests {
                                                    view! { <span class="muted">"No tests yet"</span> }.into_any()
                                                } else {
                                                    view! {
                                                        <table class="table" aria-label="Control tests">
                                                            <thead>
                                                                <tr>
                                                                    <th>"Control"</th>
                                                                    <th>"Result"</th>
                                                                    <th>"Evidence"</th>
                                                                    <th>"Tested by"</th>
                                                                </tr>
                                                            </thead>
                                                            <tbody>{test_rows}</tbody>
                                                        </table>
                                                    }.into_any()
                                                }}
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view();
                            view! {
                                <table class="table" data-testid="assessments-table">
                                    <thead>
                                        <tr>
                                            <th>"Status"</th>
                                            <th>"Criteria"</th>
                                            <th>"Period"</th>
                                            <th>"Assessor"</th>
                                            <th>"Tests"</th>
                                            <th>"Actions"</th>
                                            <th>"Recorded tests"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{row_views}</tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
            </section>
        </div>
    }
}

// ── Findings & CAPA ──────────────────────────────────────────────────────────────────────

#[component]
fn FindingsTab(
    mode: RwSignal<String>,
    project_id: RwSignal<String>,
    refresh: RwSignal<u32>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let me_id = current_user_id(ctx);

    let findings = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let granted = ctx.has_action("compliance.findings_list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            invoke_verbatim(ctx, "compliance.findings_list", json!({}), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    let capas = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let granted = ctx.has_action("compliance.capa_list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            invoke_verbatim(ctx, "compliance.capa_list", json!({}), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    // Finding form.
    let f_title = RwSignal::new(String::new());
    let f_description = RwSignal::new(String::new());
    let f_severity = RwSignal::new("high".to_owned());
    let f_owner = RwSignal::new(me_id.clone());
    let f_due_on = RwSignal::new(date_after_days(30));
    let f_root_cause = RwSignal::new(String::new());
    let f_error = RwSignal::new(Option::<String>::None);

    let submit_finding = Callback::new(move |_: ()| {
        let mut input = Map::new();
        for (key, value) in [
            ("title", f_title.get_untracked().trim().to_owned()),
            (
                "description",
                f_description.get_untracked().trim().to_owned(),
            ),
            ("severity", f_severity.get_untracked().trim().to_owned()),
            ("owner_user_id", f_owner.get_untracked().trim().to_owned()),
            ("due_on", f_due_on.get_untracked().trim().to_owned()),
            ("root_cause", f_root_cause.get_untracked().trim().to_owned()),
        ] {
            if !value.is_empty() {
                input.insert(key.to_owned(), json!(value));
            }
        }
        f_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.findings_create",
                Value::Object(input),
                None,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Finding created.".to_owned()));
                    f_title.set(String::new());
                    f_description.set(String::new());
                    f_root_cause.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => f_error.set(Some(message)),
            }
        });
    });

    // Finding closure panel.
    let close_row = RwSignal::new(Option::<Value>::None);
    let close_evidence = RwSignal::new(String::new());
    let close_error = RwSignal::new(Option::<String>::None);
    let finding_action_error = RwSignal::new(Option::<String>::None);

    let open_close = Callback::new(move |row: Value| {
        close_evidence.set(String::new());
        close_error.set(None);
        close_row.set(Some(row));
    });

    let submit_close = Callback::new(move |_: ()| {
        let Some(row) = close_row.get_untracked() else {
            return;
        };
        let id = text(&row, "id");
        if id.is_empty() {
            close_error.set(Some("The finding row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        let evidence = evidence_value(&close_evidence.get_untracked());
        close_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.findings_verify_close",
                json!({ "id": id, "closure_evidence": evidence }),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Finding closed.".to_owned()));
                    close_row.set(None);
                    refresh.update(|count| *count += 1);
                }
                Err(message) => close_error.set(Some(message)),
            }
        });
    });

    let move_remediation = Callback::new(move |row: Value| {
        let id = text(&row, "id");
        if id.is_empty() {
            finding_action_error.set(Some("The finding row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        finding_action_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.findings_update",
                json!({ "id": id, "status": "in_remediation" }),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Finding moved to remediation.".to_owned()));
                    refresh.update(|count| *count += 1);
                }
                Err(message) => finding_action_error.set(Some(message)),
            }
        });
    });

    // CAPA form.
    let capa_finding_id = RwSignal::new(String::new());
    let capa_description = RwSignal::new(String::new());
    let capa_owner = RwSignal::new(me_id);
    let capa_due_on = RwSignal::new(date_after_days(30));
    let capa_work_package_id = RwSignal::new(String::new());
    let capa_card_id = RwSignal::new(String::new());
    let capa_error = RwSignal::new(Option::<String>::None);
    let capa_busy = RwSignal::new(false);

    let submit_capa = Callback::new(move |_: ()| {
        let mut input = Map::new();
        for (key, value) in [
            (
                "finding_id",
                capa_finding_id.get_untracked().trim().to_owned(),
            ),
            (
                "description",
                capa_description.get_untracked().trim().to_owned(),
            ),
            (
                "owner_user_id",
                capa_owner.get_untracked().trim().to_owned(),
            ),
            ("due_on", capa_due_on.get_untracked().trim().to_owned()),
            (
                "work_package_id",
                capa_work_package_id.get_untracked().trim().to_owned(),
            ),
            ("card_id", capa_card_id.get_untracked().trim().to_owned()),
        ] {
            if !value.is_empty() {
                input.insert(key.to_owned(), json!(value));
            }
        }
        capa_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(ctx, "compliance.capa_create", Value::Object(input), None).await {
                Ok(_) => {
                    notice.set(Some("CAPA action created.".to_owned()));
                    capa_description.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => capa_error.set(Some(message)),
            }
        });
    });

    let make_remediation = Callback::new(move |_: ()| {
        if mode.get_untracked() != "project" {
            capa_error.set(Some(
                "Select a project scope to create a remediation work package.".to_owned(),
            ));
            return;
        }
        let project = project_id.get_untracked();
        if project.trim().is_empty() {
            capa_error.set(Some(
                "Select a project scope to create a remediation work package.".to_owned(),
            ));
            return;
        }
        let description = capa_description.get_untracked().trim().to_owned();
        let title = if description.is_empty() {
            "CAPA remediation".to_owned()
        } else if description.chars().count() > 80 {
            format!(
                "Remediation: {}",
                description.chars().take(80).collect::<String>()
            )
        } else {
            format!("Remediation: {description}")
        };
        let body = description.clone();
        capa_error.set(None);
        capa_busy.set(true);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match create_remediation_work_package(ctx, &project, &title, &body).await {
                Ok((card_id, work_package_id)) => {
                    capa_busy.set(false);
                    capa_card_id.set(card_id.clone());
                    capa_work_package_id.set(work_package_id.clone());
                    notice.set(Some(format!(
                        "Remediation work package created: card {card_id}, work package {work_package_id}."
                    )));
                }
                Err(message) => {
                    capa_busy.set(false);
                    capa_error.set(Some(message));
                }
            }
        });
    });

    let capa_action_error = RwSignal::new(Option::<String>::None);
    let mark_capa_done = Callback::new(move |row: Value| {
        let id = text(&row, "id");
        if id.is_empty() {
            capa_action_error.set(Some("The CAPA row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        capa_action_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.capa_update",
                json!({ "id": id, "status": "done" }),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("CAPA action marked done.".to_owned()));
                    refresh.update(|count| *count += 1);
                }
                Err(message) => capa_action_error.set(Some(message)),
            }
        });
    });

    let can_create_finding = ctx.has_action("compliance.findings_create");
    let can_verify_close = ctx.has_action("compliance.findings_verify_close");
    let can_update_finding = ctx.has_action("compliance.findings_update");
    let can_create_capa = ctx.has_action("compliance.capa_create");
    let can_update_capa = ctx.has_action("compliance.capa_update");
    let can_make_remediation = ctx.has_action("cards.create") && ctx.has_action("wbs.create");

    view! {
        <div data-testid="governance-findings">
            <section class="panel" data-testid="finding-create-panel">
                <div class="panel-head"><h2>"New finding"</h2></div>
                <div class="panel-body" data-testid="finding-create-form">
                    <div class="row">
                        <label class="field">
                            <span>"Title"</span>
                            <input
                                class="input"
                                data-testid="finding-create-title"
                                prop:value=move || f_title.get()
                                on:input=move |event| f_title.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Description"</span>
                            <input
                                class="input"
                                data-testid="finding-create-description"
                                prop:value=move || f_description.get()
                                on:input=move |event| f_description.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Severity"</span>
                            <select
                                data-testid="finding-create-severity"
                                on:change=move |event| f_severity.set(event_target_value(&event))
                            >
                                {["low", "medium", "high", "critical"]
                                    .into_iter()
                                    .map(|option| {
                                        let value = option.to_owned();
                                        let value_for_selected = value.clone();
                                        view! {
                                            <option
                                                value=value
                                                selected=move || f_severity.get() == value_for_selected
                                            >
                                                {option}
                                            </option>
                                        }
                                    })
                                    .collect_view()}
                            </select>
                        </label>
                    </div>
                    <div class="row">
                        <label class="field">
                            <span>"Owner user id"</span>
                            <input
                                class="input mono"
                                data-testid="finding-create-owner"
                                prop:value=move || f_owner.get()
                                on:input=move |event| f_owner.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Due on"</span>
                            <input
                                class="input"
                                type="date"
                                data-testid="finding-create-due-on"
                                prop:value=move || f_due_on.get()
                                on:input=move |event| f_due_on.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Root cause"</span>
                            <input
                                class="input"
                                data-testid="finding-create-root-cause"
                                prop:value=move || f_root_cause.get()
                                on:input=move |event| f_root_cause.set(event_target_value(&event))
                            />
                        </label>
                        <button
                            class="btn primary"
                            data-testid="finding-create-submit"
                            disabled=!can_create_finding
                            on:click=move |_| submit_finding.run(())
                        >
                            "Create finding"
                        </button>
                    </div>
                    {move || f_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="finding-create-error">{message}</p>
                    })}
                </div>
            </section>

            <section class="panel" data-testid="findings-panel">
                <div class="panel-head"><h2>"Findings"</h2></div>
                <div class="panel-body">
                    {move || finding_action_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="finding-action-error">{message}</p>
                    })}
                    {move || match findings.get() {
                        None => view! { <p class="muted" data-testid="findings-loading">"Reading findings…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <div class="panel problem" role="alert" data-testid="findings-error">
                                <h2>"Findings unavailable"</h2>
                                <p>{error}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(data)) => {
                            let rows = items(&data);
                            if rows.is_empty() {
                                return view! { <Empty message="No findings recorded.".to_owned()/> }.into_any();
                            }
                            let close_cb = open_close.clone();
                            let remediation_cb = move_remediation.clone();
                            let row_views = rows
                                .into_iter()
                                .map(|row| {
                                    let row_id = text(&row, "id");
                                    let title = dash(&row, "title");
                                    let severity = dash(&row, "severity");
                                    let status_value = dash(&row, "status");
                                    let owner = owner_label(&row);
                                    let due = dash(&row, "due_on");
                                    let root_cause = dash(&row, "root_cause");
                                    let closed_by = short_id(Some(text(&row, "closed_by").as_str()));
                                    let can_close = status_value != "closed" && can_verify_close;
                                    let can_remediate = status_value == "open" && can_update_finding;
                                    let close_row_value = row.clone();
                                    let remediation_row = row.clone();
                                    let close_cb = close_cb.clone();
                                    let remediation_cb = remediation_cb.clone();
                                    view! {
                                        <tr
                                            data-testid="finding-row"
                                            data-id=row_id.clone()
                                            data-status=status_value.clone()
                                        >
                                            <td>{title}</td>
                                            <td>{severity}</td>
                                            <td data-testid="finding-status">
                                                <StatusPill status=status_value.clone()/>
                                            </td>
                                            <td>{owner}</td>
                                            <td>{due}</td>
                                            <td>{root_cause}</td>
                                            <td>{closed_by}</td>
                                            <td>
                                                <div class="row">
                                                    <button
                                                        class="btn small"
                                                        data-testid="finding-remediation"
                                                        disabled=!can_remediate
                                                        on:click=move |_| remediation_cb.run(remediation_row.clone())
                                                    >
                                                        "Move to remediation"
                                                    </button>
                                                    <button
                                                        class="btn small"
                                                        data-testid="finding-verify-close"
                                                        disabled=!can_close
                                                        on:click=move |_| close_cb.run(close_row_value.clone())
                                                    >
                                                        "Verify close"
                                                    </button>
                                                </div>
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view();
                            view! {
                                <table class="table" data-testid="findings-table">
                                    <thead>
                                        <tr>
                                            <th>"Title"</th>
                                            <th>"Severity"</th>
                                            <th>"Status"</th>
                                            <th>"Owner"</th>
                                            <th>"Due on"</th>
                                            <th>"Root cause"</th>
                                            <th>"Closed by"</th>
                                            <th>"Actions"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{row_views}</tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
            </section>

            {move || match close_row.get() {
                Some(row) => {
                    let save = submit_close.clone();
                    let cancel = Callback::new(move |_: ()| {
                        close_row.set(None);
                        close_error.set(None);
                    });
                    view! {
                        <section class="panel" data-testid="finding-close-panel">
                            <div class="panel-head">
                                <h2>{format!("Verify close — {}", dash(&row, "title"))}</h2>
                                <button class="btn small" on:click=move |_| cancel.run(())>"Close"</button>
                            </div>
                            <div class="panel-body">
                                <p class="muted">
                                    "A distinct verifier must close the finding with evidence; the owner's attempt is refused by the server."
                                </p>
                                <label class="field">
                                    <span>"Closure evidence"</span>
                                    <textarea
                                        rows="3"
                                        data-testid="finding-close-evidence"
                                        placeholder="evidence/verified-remediation or JSON"
                                        prop:value=move || close_evidence.get()
                                        on:input=move |event| close_evidence.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <div class="row">
                                    <button
                                        class="btn primary"
                                        data-testid="finding-close-submit"
                                        on:click=move |_| save.run(())
                                    >
                                        "Record verified close"
                                    </button>
                                </div>
                                {move || close_error.get().map(|message| view! {
                                    <p class="notice" role="alert" data-testid="finding-close-error">{message}</p>
                                })}
                            </div>
                        </section>
                    }.into_any()
                }
                None => view! { <span hidden=true></span> }.into_any(),
            }}

            <section class="panel" data-testid="capa-create-panel">
                <div class="panel-head"><h2>"New CAPA action"</h2></div>
                <div class="panel-body" data-testid="capa-create-form">
                    <div class="row">
                        <label class="field">
                            <span>"Finding"</span>
                            <select
                                data-testid="capa-create-finding"
                                on:change=move |event| capa_finding_id.set(event_target_value(&event))
                            >
                                <option value="">"Choose a finding…"</option>
                                {move || match findings.get() {
                                    Some(Ok(data)) => items(&data)
                                        .into_iter()
                                        .map(|row| {
                                            let id = text(&row, "id");
                                            let id_for_selected = id.clone();
                                            let label = format!(
                                                "{} · {} ({})",
                                                dash(&row, "severity"),
                                                dash(&row, "title"),
                                                dash(&row, "status")
                                            );
                                            view! {
                                                <option
                                                    value=id
                                                    selected=move || capa_finding_id.get() == id_for_selected
                                                >
                                                    {label}
                                                </option>
                                            }
                                        })
                                        .collect_view()
                                        .into_any(),
                                    Some(Err(error)) => view! {
                                        <option value="" disabled=move || true>
                                            {format!("Findings unavailable: {error}")}
                                        </option>
                                    }.into_any(),
                                    None => view! {
                                        <option value="" disabled=move || true>"Loading findings…"</option>
                                    }.into_any(),
                                }}
                            </select>
                        </label>
                        <label class="field">
                            <span>"Description"</span>
                            <input
                                class="input"
                                data-testid="capa-create-description"
                                prop:value=move || capa_description.get()
                                on:input=move |event| capa_description.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Owner user id"</span>
                            <input
                                class="input mono"
                                data-testid="capa-create-owner"
                                prop:value=move || capa_owner.get()
                                on:input=move |event| capa_owner.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Due on"</span>
                            <input
                                class="input"
                                type="date"
                                data-testid="capa-create-due-on"
                                prop:value=move || capa_due_on.get()
                                on:input=move |event| capa_due_on.set(event_target_value(&event))
                            />
                        </label>
                    </div>
                    <div class="row">
                        <label class="field">
                            <span>"Work package id"</span>
                            <input
                                class="input mono"
                                data-testid="capa-create-work-package-id"
                                prop:value=move || capa_work_package_id.get()
                                on:input=move |event| capa_work_package_id.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Card id"</span>
                            <input
                                class="input mono"
                                data-testid="capa-create-card-id"
                                prop:value=move || capa_card_id.get()
                                on:input=move |event| capa_card_id.set(event_target_value(&event))
                            />
                        </label>
                        <button
                            class="btn"
                            data-testid="capa-create-work-package"
                            disabled=!(can_make_remediation && mode.get() == "project")
                            on:click=move |_| make_remediation.run(())
                        >
                            {move || if capa_busy.get() {
                                "Creating work package…"
                            } else {
                                "Create remediation work package"
                            }}
                        </button>
                        <button
                            class="btn primary"
                            data-testid="capa-create-submit"
                            disabled=!can_create_capa
                            on:click=move |_| submit_capa.run(())
                        >
                            "Create CAPA action"
                        </button>
                    </div>
                    {move || capa_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="capa-create-error">{message}</p>
                    })}
                </div>
            </section>

            <section class="panel" data-testid="capas-panel">
                <div class="panel-head"><h2>"CAPA actions"</h2></div>
                <div class="panel-body">
                    {move || capa_action_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="capa-action-error">{message}</p>
                    })}
                    {move || match capas.get() {
                        None => view! { <p class="muted" data-testid="capas-loading">"Reading CAPA actions…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <div class="panel problem" role="alert" data-testid="capas-error">
                                <h2>"CAPA actions unavailable"</h2>
                                <p>{error}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(data)) => {
                            let rows = items(&data);
                            if rows.is_empty() {
                                return view! { <Empty message="No CAPA actions recorded.".to_owned()/> }.into_any();
                            }
                            let done_cb = mark_capa_done.clone();
                            let row_views = rows
                                .into_iter()
                                .map(|row| {
                                    let row_id = text(&row, "id");
                                    let finding = short_id(Some(text(&row, "finding_id").as_str()));
                                    let description = dash(&row, "description");
                                    let owner = owner_label(&row);
                                    let due = dash(&row, "due_on");
                                    let status_value = dash(&row, "status");
                                    let work_package = short_id(Some(text(&row, "work_package_id").as_str()));
                                    let card = short_id(Some(text(&row, "card_id").as_str()));
                                    let can_done = can_update_capa
                                        && (status_value == "open" || status_value == "in_progress");
                                    let click_row = row.clone();
                                    let done_cb = done_cb.clone();
                                    view! {
                                        <tr
                                            data-testid="capa-row"
                                            data-id=row_id.clone()
                                            data-status=status_value.clone()
                                        >
                                            <td class="mono">{finding}</td>
                                            <td>{description}</td>
                                            <td>{owner}</td>
                                            <td>{due}</td>
                                            <td><StatusPill status=status_value.clone()/></td>
                                            <td class="mono">{work_package}</td>
                                            <td class="mono">{card}</td>
                                            <td>
                                                <button
                                                    class="btn small"
                                                    data-testid="capa-done"
                                                    disabled=!can_done
                                                    on:click=move |_| done_cb.run(click_row.clone())
                                                >
                                                    "Mark done"
                                                </button>
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view();
                            view! {
                                <table class="table" data-testid="capas-table">
                                    <thead>
                                        <tr>
                                            <th>"Finding"</th>
                                            <th>"Description"</th>
                                            <th>"Owner"</th>
                                            <th>"Due on"</th>
                                            <th>"Status"</th>
                                            <th>"Work package"</th>
                                            <th>"Card"</th>
                                            <th>"Actions"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{row_views}</tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
            </section>
        </div>
    }
}

// ── Exceptions & Waivers ─────────────────────────────────────────────────────────────────

#[component]
fn ExceptionsTab(
    mode: RwSignal<String>,
    project_id: RwSignal<String>,
    refresh: RwSignal<u32>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let me_id = current_user_id(ctx);

    let exceptions = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let granted = ctx.has_action("compliance.exceptions_list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            invoke_verbatim(ctx, "compliance.exceptions_list", json!({}), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    let waivers = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let m = mode.get();
        let pr = project_id.get();
        let granted = ctx.has_action("architecture.waivers_list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            let mut input = Map::new();
            if m == "project" && !pr.trim().is_empty() {
                input.insert("project_id".to_owned(), json!(pr.trim()));
            }
            invoke_verbatim(ctx, "architecture.waivers_list", Value::Object(input), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    let approvals = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let granted = ctx.has_action("approvals.list");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            invoke_verbatim(
                ctx,
                "approvals.list",
                json!({ "status": "pending", "limit": 100 }),
                None,
            )
            .await
            .map(|invocation| invocation.output)
        }
    });

    // Exception request form.
    let ex_control_id = RwSignal::new(String::new());
    let ex_obligation_id = RwSignal::new(String::new());
    let ex_owner = RwSignal::new(me_id);
    let ex_reason = RwSignal::new(String::new());
    let ex_compensating = RwSignal::new(String::new());
    let ex_risk_level = RwSignal::new("medium".to_owned());
    let ex_expires_on = RwSignal::new(date_after_days(60));
    let ex_error = RwSignal::new(Option::<String>::None);

    let submit_exception = Callback::new(move |_: ()| {
        let mut input = Map::new();
        for (key, value) in [
            (
                "control_id",
                ex_control_id.get_untracked().trim().to_owned(),
            ),
            (
                "obligation_id",
                ex_obligation_id.get_untracked().trim().to_owned(),
            ),
            (
                "accepting_owner_user_id",
                ex_owner.get_untracked().trim().to_owned(),
            ),
            ("reason", ex_reason.get_untracked().trim().to_owned()),
            (
                "compensating_control",
                ex_compensating.get_untracked().trim().to_owned(),
            ),
            (
                "risk_level",
                ex_risk_level.get_untracked().trim().to_owned(),
            ),
            (
                "expires_on",
                ex_expires_on.get_untracked().trim().to_owned(),
            ),
        ] {
            if !value.is_empty() {
                input.insert(key.to_owned(), json!(value));
            }
        }
        ex_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.exceptions_request",
                Value::Object(input),
                None,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Exception requested.".to_owned()));
                    ex_reason.set(String::new());
                    ex_compensating.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => ex_error.set(Some(message)),
            }
        });
    });

    // Exception renew/close panels.
    let ex_panel_row = RwSignal::new(Option::<Value>::None);
    let ex_panel_kind = RwSignal::new(String::new());
    let ex_renew_date = RwSignal::new(date_after_days(90));
    let ex_close_evidence = RwSignal::new(String::new());
    let ex_panel_error = RwSignal::new(Option::<String>::None);

    let open_exception_panel = Callback::new(move |(kind, row): (String, Value)| {
        ex_panel_error.set(None);
        ex_renew_date.set(date_after_days(90));
        ex_close_evidence.set(String::new());
        ex_panel_kind.set(kind);
        ex_panel_row.set(Some(row));
    });

    let close_exception_panel = Callback::new(move |_: ()| {
        ex_panel_row.set(None);
        ex_panel_kind.set(String::new());
        ex_panel_error.set(None);
    });

    let submit_exception_renew = Callback::new(move |_: ()| {
        let Some(row) = ex_panel_row.get_untracked() else {
            return;
        };
        let id = text(&row, "id");
        if id.is_empty() {
            ex_panel_error.set(Some("The exception row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        let expires_on = ex_renew_date.get_untracked().trim().to_owned();
        let mut input = Map::new();
        input.insert("id".to_owned(), json!(id));
        if !expires_on.is_empty() {
            input.insert("expires_on".to_owned(), json!(expires_on));
        }
        ex_panel_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.exceptions_renew",
                Value::Object(input),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Exception renewed.".to_owned()));
                    ex_panel_row.set(None);
                    ex_panel_kind.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => ex_panel_error.set(Some(message)),
            }
        });
    });

    let submit_exception_close = Callback::new(move |_: ()| {
        let Some(row) = ex_panel_row.get_untracked() else {
            return;
        };
        let id = text(&row, "id");
        if id.is_empty() {
            ex_panel_error.set(Some("The exception row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        let evidence = evidence_value(&ex_close_evidence.get_untracked());
        ex_panel_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "compliance.exceptions_close",
                json!({ "id": id, "closure_evidence": evidence }),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Exception closed.".to_owned()));
                    ex_panel_row.set(None);
                    ex_panel_kind.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => ex_panel_error.set(Some(message)),
            }
        });
    });

    // Waiver renew/close panels.
    let waiver_panel_row = RwSignal::new(Option::<Value>::None);
    let waiver_panel_kind = RwSignal::new(String::new());
    let waiver_renew_date = RwSignal::new(date_after_days(90));
    let waiver_close_evidence = RwSignal::new(String::new());
    let waiver_panel_error = RwSignal::new(Option::<String>::None);

    let open_waiver_panel = Callback::new(move |(kind, row): (String, Value)| {
        waiver_panel_error.set(None);
        waiver_renew_date.set(date_after_days(90));
        waiver_close_evidence.set(String::new());
        waiver_panel_kind.set(kind);
        waiver_panel_row.set(Some(row));
    });

    let close_waiver_panel = Callback::new(move |_: ()| {
        waiver_panel_row.set(None);
        waiver_panel_kind.set(String::new());
        waiver_panel_error.set(None);
    });

    let submit_waiver_renew = Callback::new(move |_: ()| {
        let Some(row) = waiver_panel_row.get_untracked() else {
            return;
        };
        let id = text(&row, "id");
        if id.is_empty() {
            waiver_panel_error.set(Some("The waiver row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        let date = waiver_renew_date.get_untracked().trim().to_owned();
        let mut input = Map::new();
        input.insert("id".to_owned(), json!(id));
        if !date.is_empty() {
            input.insert(
                "reassessment_at".to_owned(),
                json!(format!("{date}T00:00:00Z")),
            );
        }
        waiver_panel_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "architecture.waivers_renew",
                Value::Object(input),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Waiver renewed.".to_owned()));
                    waiver_panel_row.set(None);
                    waiver_panel_kind.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => waiver_panel_error.set(Some(message)),
            }
        });
    });

    let submit_waiver_close = Callback::new(move |_: ()| {
        let Some(row) = waiver_panel_row.get_untracked() else {
            return;
        };
        let id = text(&row, "id");
        if id.is_empty() {
            waiver_panel_error.set(Some("The waiver row has no id.".to_owned()));
            return;
        }
        let version = value_i64(&row, "version");
        let evidence = evidence_value(&waiver_close_evidence.get_untracked());
        waiver_panel_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "architecture.waivers_close",
                json!({ "id": id, "closure_evidence": evidence }),
                version,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Waiver closed.".to_owned()));
                    waiver_panel_row.set(None);
                    waiver_panel_kind.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(message) => waiver_panel_error.set(Some(message)),
            }
        });
    });

    // Approvals decide (compliance_exception gates).
    let approval_error = RwSignal::new(Option::<String>::None);
    let decide_approval = Callback::new(move |(approval_id, decision): (String, String)| {
        approval_error.set(None);
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match invoke_verbatim(
                ctx,
                "approvals.decide",
                json!({ "approval_id": approval_id, "decision": decision }),
                None,
            )
            .await
            {
                Ok(_) => {
                    notice.set(Some("Approval decision recorded.".to_owned()));
                    refresh.update(|count| *count += 1);
                }
                Err(message) => approval_error.set(Some(message)),
            }
        });
    });

    let can_request_exception = ctx.has_action("compliance.exceptions_request");
    let can_renew_exception = ctx.has_action("compliance.exceptions_renew");
    let can_close_exception = ctx.has_action("compliance.exceptions_close");
    let can_renew_waiver = ctx.has_action("architecture.waivers_renew");
    let can_close_waiver = ctx.has_action("architecture.waivers_close");
    let can_decide = ctx.has_action("approvals.decide");
    let can_list_waivers = ctx.has_action("architecture.waivers_list");

    view! {
        <div data-testid="governance-exceptions">
            <section class="panel" data-testid="exception-request-panel">
                <div class="panel-head"><h2>"Request exception"</h2></div>
                <div class="panel-body" data-testid="exception-request-form">
                    <div class="row">
                        <label class="field">
                            <span>"Control id (optional)"</span>
                            <input
                                class="input mono"
                                data-testid="exception-request-control"
                                prop:value=move || ex_control_id.get()
                                on:input=move |event| ex_control_id.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Obligation id (optional)"</span>
                            <input
                                class="input mono"
                                data-testid="exception-request-obligation"
                                prop:value=move || ex_obligation_id.get()
                                on:input=move |event| ex_obligation_id.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Accepting owner user id"</span>
                            <input
                                class="input mono"
                                data-testid="exception-request-owner"
                                prop:value=move || ex_owner.get()
                                on:input=move |event| ex_owner.set(event_target_value(&event))
                            />
                        </label>
                    </div>
                    <div class="row">
                        <label class="field">
                            <span>"Reason"</span>
                            <input
                                class="input"
                                data-testid="exception-request-reason"
                                prop:value=move || ex_reason.get()
                                on:input=move |event| ex_reason.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Compensating control"</span>
                            <input
                                class="input"
                                data-testid="exception-request-compensating"
                                prop:value=move || ex_compensating.get()
                                on:input=move |event| ex_compensating.set(event_target_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Risk level"</span>
                            <select
                                data-testid="exception-request-risk-level"
                                on:change=move |event| ex_risk_level.set(event_target_value(&event))
                            >
                                {["low", "medium", "high", "critical"]
                                    .into_iter()
                                    .map(|option| {
                                        let value = option.to_owned();
                                        let value_for_selected = value.clone();
                                        view! {
                                            <option
                                                value=value
                                                selected=move || ex_risk_level.get() == value_for_selected
                                            >
                                                {option}
                                            </option>
                                        }
                                    })
                                    .collect_view()}
                            </select>
                        </label>
                        <label class="field">
                            <span>"Expires on"</span>
                            <input
                                class="input"
                                type="date"
                                data-testid="exception-request-expires-on"
                                prop:value=move || ex_expires_on.get()
                                on:input=move |event| ex_expires_on.set(event_target_value(&event))
                            />
                        </label>
                        <button
                            class="btn primary"
                            data-testid="exception-request-submit"
                            disabled=!can_request_exception
                            on:click=move |_| submit_exception.run(())
                        >
                            "Request exception"
                        </button>
                    </div>
                    {move || ex_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="exception-request-error">{message}</p>
                    })}
                </div>
            </section>

            <section class="panel" data-testid="exceptions-panel">
                <div class="panel-head"><h2>"Compliance exceptions"</h2></div>
                <div class="panel-body">
                    {move || match exceptions.get() {
                        None => view! { <p class="muted" data-testid="exceptions-loading">"Reading exceptions…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <div class="panel problem" role="alert" data-testid="exceptions-error">
                                <h2>"Exceptions unavailable"</h2>
                                <p>{error}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(data)) => {
                            let rows = items(&data);
                            if rows.is_empty() {
                                return view! { <Empty message="No compliance exceptions.".to_owned()/> }.into_any();
                            }
                            let open_cb = open_exception_panel.clone();
                            let row_views = rows
                                .into_iter()
                                .map(|row| {
                                    let row_id = text(&row, "id");
                                    let status_value = dash(&row, "status");
                                    let risk = dash(&row, "risk_level");
                                    let reason = dash(&row, "reason");
                                    let owner = owner_label(&row);
                                    let compensating = dash(&row, "compensating_control");
                                    let expires = dash(&row, "expires_on");
                                    let approval_status = dash(&row, "approval_status");
                                    let approval_id = text(&row, "approval_id");
                                    let version = value_i64(&row, "version")
                                        .map(|value| value.to_string())
                                        .unwrap_or_else(|| "—".to_owned());
                                    let renew_row = row.clone();
                                    let close_row_value = row.clone();
                                    let open_close = open_cb.clone();
                                    let open_renew = open_cb.clone();
                                    let can_pending_approval = can_decide
                                        && !approval_id.is_empty()
                                        && approval_status != "approved"
                                        && status_value != "closed";
                                    let approve_id = approval_id.clone();
                                    let reject_id = approval_id.clone();
                                    let decide = decide_approval.clone();
                                    let decide_reject = decide_approval.clone();
                                    view! {
                                        <tr
                                            data-testid="exception-row"
                                            data-id=row_id.clone()
                                            data-status=status_value.clone()
                                        >
                                            <td data-testid="exception-status">
                                                <StatusPill status=status_value.clone()/>
                                            </td>
                                            <td>{risk}</td>
                                            <td>{reason}</td>
                                            <td>{owner}</td>
                                            <td>{compensating}</td>
                                            <td>{expires}</td>
                                            <td data-testid="exception-approval-status">
                                                {if approval_status.is_empty() { "—".to_owned() } else { approval_status.clone() }}
                                            </td>
                                            <td class="mono">{version}</td>
                                            <td>
                                                <div class="row">
                                                    <button
                                                        class="btn small"
                                                        data-testid="exception-renew"
                                                        disabled=!can_renew_exception
                                                        on:click=move |_| open_renew.run(("renew".to_owned(), renew_row.clone()))
                                                    >
                                                        "Renew"
                                                    </button>
                                                    <button
                                                        class="btn small"
                                                        data-testid="exception-close"
                                                        disabled=!can_close_exception
                                                        on:click=move |_| open_close.run(("close".to_owned(), close_row_value.clone()))
                                                    >
                                                        "Close"
                                                    </button>
                                                    <button
                                                        class="btn small"
                                                        data-testid="exception-approve"
                                                        disabled=!can_pending_approval
                                                        on:click=move |_| decide.run((approve_id.clone(), "approve".to_owned()))
                                                    >
                                                        "Approve"
                                                    </button>
                                                    <button
                                                        class="btn small"
                                                        data-testid="exception-reject"
                                                        disabled=!can_pending_approval
                                                        on:click=move |_| decide_reject.run((reject_id.clone(), "reject".to_owned()))
                                                    >
                                                        "Reject"
                                                    </button>
                                                </div>
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view();
                            view! {
                                <table class="table" data-testid="exceptions-table">
                                    <thead>
                                        <tr>
                                            <th>"Status"</th>
                                            <th>"Risk"</th>
                                            <th>"Reason"</th>
                                            <th>"Accepting owner"</th>
                                            <th>"Compensating control"</th>
                                            <th>"Expires on"</th>
                                            <th>"Approval"</th>
                                            <th>"Version"</th>
                                            <th>"Actions"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{row_views}</tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
            </section>

            <section class="panel" data-testid="exception-approvals-panel">
                <div class="panel-head"><h2>"Pending exception approvals"</h2></div>
                <div class="panel-body">
                    {move || approval_error.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="exception-approval-error">{message}</p>
                    })}
                    {move || match approvals.get() {
                        None => view! { <p class="muted" data-testid="exception-approvals-loading">"Reading pending approvals…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <div class="panel problem" role="alert" data-testid="exception-approvals-error">
                                <h2>"Approvals unavailable"</h2>
                                <p>{error}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(data)) => {
                            let rows: Vec<Value> = items(&data)
                                .into_iter()
                                .filter(|row| text(row, "gate") == "compliance_exception")
                                .collect();
                            if rows.is_empty() {
                                return view! { <Empty message="No pending compliance exception approvals.".to_owned()/> }.into_any();
                            }
                            let decide = decide_approval.clone();
                            let decide_reject = decide_approval.clone();
                            let row_views = rows
                                .into_iter()
                                .map(|row| {
                                    let row_id = text(&row, "id");
                                    let gate = dash(&row, "gate");
                                    let description = dash(&row, "description");
                                    let requested_by = short_id(Some(text(&row, "requested_by").as_str()));
                                    let approve_id = row_id.clone();
                                    let reject_id = row_id.clone();
                                    let decide = decide.clone();
                                    let decide_reject = decide_reject.clone();
                                    view! {
                                        <tr data-testid="exception-approval-row" data-id=row_id.clone()>
                                            <td class="mono">{gate}</td>
                                            <td>{description}</td>
                                            <td>{requested_by}</td>
                                            <td>
                                                <div class="row">
                                                    <button
                                                        class="btn small"
                                                        data-testid="exception-approval-approve"
                                                        disabled=!can_decide
                                                        on:click=move |_| decide.run((approve_id.clone(), "approve".to_owned()))
                                                    >
                                                        "Approve"
                                                    </button>
                                                    <button
                                                        class="btn small"
                                                        data-testid="exception-approval-reject"
                                                        disabled=!can_decide
                                                        on:click=move |_| decide_reject.run((reject_id.clone(), "reject".to_owned()))
                                                    >
                                                        "Reject"
                                                    </button>
                                                </div>
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view();
                            view! {
                                <table class="table" data-testid="exception-approvals-table">
                                    <thead>
                                        <tr>
                                            <th>"Gate"</th>
                                            <th>"Description"</th>
                                            <th>"Requested by"</th>
                                            <th>"Actions"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{row_views}</tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
            </section>

            {move || match (ex_panel_row.get(), ex_panel_kind.get()) {
                (Some(row), kind) if kind == "renew" => {
                    let cancel = close_exception_panel.clone();
                    let save = submit_exception_renew.clone();
                    view! {
                        <section class="panel" data-testid="exception-renew-panel">
                            <div class="panel-head">
                                <h2>{format!("Renew exception — {}", dash(&row, "reason"))}</h2>
                                <button class="btn small" on:click=move |_| cancel.run(())>"Close"</button>
                            </div>
                            <div class="panel-body">
                                <label class="field">
                                    <span>"New expiry date"</span>
                                    <input
                                        class="input"
                                        type="date"
                                        data-testid="exception-renew-date"
                                        prop:value=move || ex_renew_date.get()
                                        on:input=move |event| ex_renew_date.set(event_target_value(&event))
                                    />
                                </label>
                                <div class="row">
                                    <button
                                        class="btn primary"
                                        data-testid="exception-renew-submit"
                                        on:click=move |_| save.run(())
                                    >
                                        "Renew exception"
                                    </button>
                                </div>
                                {move || ex_panel_error.get().map(|message| view! {
                                    <p class="notice" role="alert" data-testid="exception-renew-error">{message}</p>
                                })}
                            </div>
                        </section>
                    }.into_any()
                }
                (Some(row), kind) if kind == "close" => {
                    let cancel = close_exception_panel.clone();
                    let save = submit_exception_close.clone();
                    view! {
                        <section class="panel" data-testid="exception-close-panel">
                            <div class="panel-head">
                                <h2>{format!("Close exception — {}", dash(&row, "reason"))}</h2>
                                <button class="btn small" on:click=move |_| cancel.run(())>"Close"</button>
                            </div>
                            <div class="panel-body">
                                <label class="field">
                                    <span>"Closure evidence"</span>
                                    <textarea
                                        rows="2"
                                        data-testid="exception-close-evidence"
                                        prop:value=move || ex_close_evidence.get()
                                        on:input=move |event| ex_close_evidence.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <div class="row">
                                    <button
                                        class="btn primary"
                                        data-testid="exception-close-submit"
                                        on:click=move |_| save.run(())
                                    >
                                        "Close exception"
                                    </button>
                                </div>
                                {move || ex_panel_error.get().map(|message| view! {
                                    <p class="notice" role="alert" data-testid="exception-close-error">{message}</p>
                                })}
                            </div>
                        </section>
                    }.into_any()
                }
                _ => view! { <span hidden=true></span> }.into_any(),
            }}

            <section class="panel" data-testid="waivers-panel">
                <div class="panel-head"><h2>"Architecture waivers"</h2></div>
                <div class="panel-body">
                    {if !can_list_waivers {
                        view! {
                            <p class="muted" role="note" data-testid="waivers-permission-absent">
                                "architecture.waivers_list is not in this role's manifest, so waivers are unavailable to your role."
                            </p>
                        }.into_any()
                    } else {
                        view! { <span hidden=true></span> }.into_any()
                    }}
                    {move || match waivers.get() {
                        None => view! { <p class="muted" data-testid="waivers-loading">"Reading waivers…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <div class="panel problem" role="alert" data-testid="waivers-error">
                                <h2>"Waivers unavailable"</h2>
                                <p>{error}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(data)) => {
                            let rows = items(&data);
                            if rows.is_empty() {
                                return view! { <Empty message="No architecture waivers in this scope.".to_owned()/> }.into_any();
                            }
                            let open_cb = open_waiver_panel.clone();
                            let row_views = rows
                                .into_iter()
                                .map(|row| {
                                    let row_id = text(&row, "id");
                                    let reason = dash(&row, "reason");
                                    let owner = owner_label(&row);
                                    let reassessment = dash(&row, "reassessment_at");
                                    let status_value = dash(&row, "status");
                                    let version = value_i64(&row, "version")
                                        .map(|value| value.to_string())
                                        .unwrap_or_else(|| "—".to_owned());
                                    let closed = status_value == "closed";
                                    let renew_row = row.clone();
                                    let close_row_value = row.clone();
                                    let open_renew = open_cb.clone();
                                    let open_close = open_cb.clone();
                                    view! {
                                        <tr
                                            data-testid="waiver-row"
                                            data-id=row_id.clone()
                                            data-status=status_value.clone()
                                        >
                                            <td>{reason}</td>
                                            <td>{owner}</td>
                                            <td data-testid="waiver-reassessment">{reassessment}</td>
                                            <td data-testid="waiver-status">
                                                <StatusPill status=status_value.clone()/>
                                            </td>
                                            <td class="mono">{version}</td>
                                            <td>
                                                <div class="row">
                                                    <button
                                                        class="btn small"
                                                        data-testid="waiver-renew"
                                                        disabled=!(can_renew_waiver && !closed)
                                                        on:click=move |_| open_renew.run(("renew".to_owned(), renew_row.clone()))
                                                    >
                                                        "Renew"
                                                    </button>
                                                    <button
                                                        class="btn small"
                                                        data-testid="waiver-close"
                                                        disabled=!(can_close_waiver && !closed)
                                                        on:click=move |_| open_close.run(("close".to_owned(), close_row_value.clone()))
                                                    >
                                                        "Close"
                                                    </button>
                                                </div>
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view();
                            view! {
                                <table class="table" data-testid="waivers-table">
                                    <thead>
                                        <tr>
                                            <th>"Reason"</th>
                                            <th>"Accepting owner"</th>
                                            <th>"Reassessment"</th>
                                            <th>"Status"</th>
                                            <th>"Version"</th>
                                            <th>"Actions"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{row_views}</tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
            </section>

            {move || match (waiver_panel_row.get(), waiver_panel_kind.get()) {
                (Some(row), kind) if kind == "renew" => {
                    let cancel = close_waiver_panel.clone();
                    let save = submit_waiver_renew.clone();
                    view! {
                        <section class="panel" data-testid="waiver-renew-panel">
                            <div class="panel-head">
                                <h2>{format!("Renew waiver — {}", dash(&row, "reason"))}</h2>
                                <button class="btn small" on:click=move |_| cancel.run(())>"Close"</button>
                            </div>
                            <div class="panel-body">
                                <label class="field">
                                    <span>"New reassessment date"</span>
                                    <input
                                        class="input"
                                        type="date"
                                        data-testid="waiver-renew-date"
                                        prop:value=move || waiver_renew_date.get()
                                        on:input=move |event| waiver_renew_date.set(event_target_value(&event))
                                    />
                                </label>
                                <div class="row">
                                    <button
                                        class="btn primary"
                                        data-testid="waiver-renew-submit"
                                        on:click=move |_| save.run(())
                                    >
                                        "Renew waiver"
                                    </button>
                                </div>
                                {move || waiver_panel_error.get().map(|message| view! {
                                    <p class="notice" role="alert" data-testid="waiver-renew-error">{message}</p>
                                })}
                            </div>
                        </section>
                    }.into_any()
                }
                (Some(row), kind) if kind == "close" => {
                    let cancel = close_waiver_panel.clone();
                    let save = submit_waiver_close.clone();
                    view! {
                        <section class="panel" data-testid="waiver-close-panel">
                            <div class="panel-head">
                                <h2>{format!("Close waiver — {}", dash(&row, "reason"))}</h2>
                                <button class="btn small" on:click=move |_| cancel.run(())>"Close"</button>
                            </div>
                            <div class="panel-body">
                                <label class="field">
                                    <span>"Closure evidence"</span>
                                    <textarea
                                        rows="2"
                                        data-testid="waiver-close-evidence"
                                        prop:value=move || waiver_close_evidence.get()
                                        on:input=move |event| waiver_close_evidence.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <div class="row">
                                    <button
                                        class="btn primary"
                                        data-testid="waiver-close-submit"
                                        on:click=move |_| save.run(())
                                    >
                                        "Close waiver"
                                    </button>
                                </div>
                                {move || waiver_panel_error.get().map(|message| view! {
                                    <p class="notice" role="alert" data-testid="waiver-close-error">{message}</p>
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

// ── Calendar ─────────────────────────────────────────────────────────────────────────────

#[component]
fn CalendarTab(
    mode: RwSignal<String>,
    programme_id: RwSignal<String>,
    project_id: RwSignal<String>,
    refresh: RwSignal<u32>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

    let governance = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        let _ = refresh.get();
        let m = mode.get();
        let p = programme_id.get();
        let pr = project_id.get();
        let granted = ctx.has_action("governance.dashboard");
        async move {
            if !granted {
                return Ok::<Value, String>(Value::Null);
            }
            let Some((key, id)) = scope_choice(&m, &p, &pr) else {
                return Ok(Value::Null);
            };
            let mut input = Map::new();
            input.insert(key.to_owned(), Value::String(id));
            invoke_verbatim(ctx, "governance.dashboard", Value::Object(input), None)
                .await
                .map(|invocation| invocation.output)
        }
    });

    view! {
        <div data-testid="governance-calendar">
            {move || {
                if !ctx.has_action("governance.dashboard") {
                    return view! {
                        <p class="muted" role="note" data-testid="calendar-permission-absent">
                            "governance.dashboard is not in this role's manifest, so the calendar is unavailable to your role."
                        </p>
                    }.into_any();
                }
                if scope_choice(&mode.get(), &programme_id.get(), &project_id.get()).is_none() {
                    return view! {
                        <Empty message="Choose a programme or project to load the calendar.".to_owned()/>
                    }.into_any();
                }
                match governance.get() {
                    None => view! { <p class="muted" data-testid="calendar-loading">"Reading the commitments calendar…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="panel problem" role="alert" data-testid="calendar-error">
                            <h2>"Calendar unavailable"</h2>
                            <p>{error}</p>
                        </div>
                    }.into_any(),
                    Some(Ok(data)) => {
                        let commitments = data.get("commitments").cloned().unwrap_or(Value::Null);
                        let rows = commitments
                            .get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let tiles = view! {
                            <div class="tiles" data-testid="calendar-tiles">
                                <Tile
                                    label="Commitments".to_owned()
                                    value=count_text(&commitments, "total")
                                    detail="in scope".to_owned()
                                />
                                <Tile
                                    label="Overdue".to_owned()
                                    value=count_text(&commitments, "overdue")
                                    detail="past due date".to_owned()
                                />
                                <Tile
                                    label="Due soon".to_owned()
                                    value=count_text(&commitments, "due_soon")
                                    detail="within 30 days".to_owned()
                                />
                                <Tile
                                    label="Upcoming".to_owned()
                                    value=count_text(&commitments, "upcoming")
                                    detail="beyond 30 days".to_owned()
                                />
                            </div>
                        };
                        if rows.is_empty() {
                            return view! {
                                <div data-testid="calendar-panel">
                                    {tiles}
                                    <Empty message="No commitments in this scope.".to_owned()/>
                                </div>
                            }.into_any();
                        }
                        let row_views = rows
                            .into_iter()
                            .map(|row| {
                                let subject_id = short_id(Some(text(&row, "subject_id").as_str()));
                                let kind = dash(&row, "kind");
                                let subject_kind = dash(&row, "subject_kind");
                                let title = dash(&row, "title");
                                let due_on = dash(&row, "due_on");
                                let status_value = dash(&row, "status");
                                view! {
                                    <tr
                                        data-testid="calendar-row"
                                        data-id=subject_id.clone()
                                        data-kind=kind.clone()
                                    >
                                        <td>{due_on}</td>
                                        <td><StatusPill status=status_value.clone()/></td>
                                        <td class="mono">{kind.clone()}</td>
                                        <td>{subject_kind}</td>
                                        <td class="mono">{subject_id.clone()}</td>
                                        <td>{title}</td>
                                    </tr>
                                }
                            })
                            .collect_view();
                        view! {
                            <div data-testid="calendar-panel">
                                {tiles}
                                <section class="panel">
                                    <div class="panel-head"><h2>"Commitments calendar"</h2></div>
                                    <div class="panel-body">
                                        <table class="table" data-testid="calendar-table">
                                            <thead>
                                                <tr>
                                                    <th>"Due on"</th>
                                                    <th>"Status"</th>
                                                    <th>"Kind"</th>
                                                    <th>"Subject kind"</th>
                                                    <th>"Subject"</th>
                                                    <th>"Title"</th>
                                                </tr>
                                            </thead>
                                            <tbody>{row_views}</tbody>
                                        </table>
                                    </div>
                                </section>
                            </div>
                        }.into_any()
                    }
                }
            }}
        </div>
    }
}

// ── Screen ───────────────────────────────────────────────────────────────────────────────

#[component]
pub fn GovernanceScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let initial = query.get_untracked();
    let initial_project = initial.get("project").unwrap_or_default();
    let initial_programme = initial.get("programme").unwrap_or_default();
    let initial_tab = initial
        .get("tab")
        .filter(|value| TABS.iter().any(|(id, _)| *id == value.as_str()))
        .unwrap_or_else(|| "overview".to_owned());
    let mode = RwSignal::new(if initial_project.trim().is_empty() {
        "programme".to_owned()
    } else {
        "project".to_owned()
    });
    let programme_id = RwSignal::new(initial_programme);
    let project_id = RwSignal::new(initial_project);
    let tab = RwSignal::new(initial_tab);
    let refresh = RwSignal::new(0u32);
    let notice = RwSignal::new(Option::<String>::None);

    let options = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _manifest = ctx.manifest.get();
        async move { load_scope_options(ctx).await }
    });
    let retry_options = Callback::new(move |_| options.refetch());

    // With no scope chosen the first programme (or, for a tenant without programmes, the first
    // project) is the default; an explicit query selection is never overwritten.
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

    view! {
        <div class="page" data-ds="studio" aria-labelledby="governance-title" data-testid="governance-screen">
            <div class="page-head">
                <div>
                    <span class="eyebrow">"Govern & comply"</span>
                    <h1 id="governance-title">"Governance & compliance"</h1>
                    <p class="muted">
                        "The served governance and compliance posture: policies, obligations and controls, assessments, findings and CAPA, exceptions and waivers, and the commitments calendar."
                    </p>
                </div>
                <button
                    class="btn"
                    data-testid="governance-refresh"
                    on:click=move |_| refresh.update(|count| *count += 1)
                >
                    "Refresh"
                </button>
            </div>

            {move || notice.get().map(|message| view! {
                <p class="notice" role="status" data-testid="governance-notice">{message}</p>
            })}

            <section class="panel" data-testid="governance-scope">
                <div class="panel-head"><h2>"Scope"</h2></div>
                <div class="panel-body">
                    <div class="row">
                        <label class="field">
                            <span>"Scope"</span>
                            <select
                                data-testid="governance-scope-mode"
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
                                        data-testid="governance-scope-project"
                                        on:change=move |event| project_id.set(event_target_value(&event))
                                    >
                                        <option value="">"Choose a project…"</option>
                                        {move || match options.get() {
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
                                        data-testid="governance-scope-project-id"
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
                                        data-testid="governance-scope-programme"
                                        on:change=move |event| programme_id.set(event_target_value(&event))
                                    >
                                        <option value="">"Choose a programme…"</option>
                                        {move || match options.get() {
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
                                        data-testid="governance-scope-programme-id"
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

            <nav class="tabs" aria-label="Governance tabs">
                {TABS.iter().map(|entry| {
                    let id = entry.0;
                    let label = entry.1;
                    view! {
                        <button
                            type="button"
                            class=move || if tab.get().as_str() == id { "tab on" } else { "tab" }
                            data-testid=format!("governance-tab-{id}")
                            on:click=move |_| tab.set(id.to_owned())
                        >
                            {label}
                        </button>
                    }
                }).collect_view()}
            </nav>

            {move || match tab.get().as_str() {
                "policies" => view! {
                    <PoliciesTab refresh=refresh notice=notice/>
                }.into_any(),
                "register" => view! {
                    <RegisterTab
                        mode=mode
                        programme_id=programme_id
                        project_id=project_id
                        refresh=refresh
                        notice=notice
                    />
                }.into_any(),
                "assessments" => view! {
                    <AssessmentsTab
                        mode=mode
                        programme_id=programme_id
                        project_id=project_id
                        refresh=refresh
                        notice=notice
                    />
                }.into_any(),
                "findings" => view! {
                    <FindingsTab
                        mode=mode
                        project_id=project_id
                        refresh=refresh
                        notice=notice
                    />
                }.into_any(),
                "exceptions" => view! {
                    <ExceptionsTab
                        mode=mode
                        project_id=project_id
                        refresh=refresh
                        notice=notice
                    />
                }.into_any(),
                "calendar" => view! {
                    <CalendarTab
                        mode=mode
                        programme_id=programme_id
                        project_id=project_id
                        refresh=refresh
                    />
                }.into_any(),
                _ => view! {
                    <OverviewTab
                        mode=mode
                        programme_id=programme_id
                        project_id=project_id
                        refresh=refresh
                        notice=notice
                    />
                }.into_any(),
            }}
        </div>
    }
}
