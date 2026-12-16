//! Organisation — the tenant's industries, departments, catalogue positions, policy sets and
//! decision ladder, carried in the studio's five tabs (conveyor#2730).
//!
//! The tabs mirror `docs/design/v2.js` organisation: Authority matrix, Approval policies,
//! Decision ladder, Refinements & laya config and Job performance. `tab=` is the URL facet, so
//! `/organisation?tab=authority` is the authority matrix deep link; an unknown tab opens the
//! authority matrix. Every read is an existing action (no new action and no new table). A read
//! absent from the principal's manifest names its gate, never an empty tenant.
//!
//! T18-2 reads the owning slices' existing actions; it adds no action and no row. The write
//! verbs (create/update/release/retire) stay with their slices; this screen renders what the
//! principal's manifest lets it read, and says so when a family is absent.

use std::collections::BTreeMap;

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, fmt_int};
use crate::screens::v2_data::{count, int, read_rows, text};
use crate::sheet::{ActionSheet, RecordBinding};
use crate::state::AppCtx;

/// The studio's five organisation tabs; `tab=` is the URL facet.
const ORG_TABS: [(&str, &str); 5] = [
    ("authority", "Authority matrix"),
    ("approval-policies", "Approval policies"),
    ("ladder", "Decision ladder"),
    ("refinements", "Refinements & laya config"),
    ("performance", "Job performance"),
];

/// Normalise the `tab=` facet; an unknown value opens the authority matrix.
fn organisation_tab(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "authority" | "authority-matrix" | "authority_matrix" => "authority",
        "approval-policies" | "approval_policies" | "approvals" | "policies" => "approval-policies",
        "ladder"
        | "decision-ladder"
        | "decision-ladder-and-ledger"
        | "decisions"
        | "decision-ledger" => "ladder",
        "refinements" | "refinements-laya" | "refinements-laya-config" | "refinements-and-laya" => {
            "refinements"
        }
        "performance" | "job-performance" | "job_performance" => "performance",
        _ => "authority",
    }
    .to_owned()
}

/// The Organisation read: one section per action family.
#[derive(Clone, Debug, Default)]
struct OrgData {
    industries: Vec<Value>,
    departments: Vec<Value>,
    jobs: Vec<Value>,
    approval_policies: Vec<Value>,
    decision_policies: Vec<Value>,
    refinements: Vec<Value>,
    laya_configs: Vec<Value>,
    ladder: Vec<Value>,
    /// `job_authorities.get` effective cells — the tenant's meta-role × action matrix rows.
    authority_matrix: Vec<Value>,
    /// `authority.list` seat-level authority rows.
    authority_rows: Vec<Value>,
}

async fn load(ctx: AppCtx) -> Result<OrgData, ApiError> {
    let client = ctx.client();
    let mut data = OrgData::default();
    if ctx.has_action("industries.list") {
        data.industries = read_rows(&client, "industries.list", json!({})).await?;
    }
    if ctx.has_action("departments.list") {
        data.departments = read_rows(&client, "departments.list", json!({})).await?;
    }
    if ctx.has_action("job_catalogue.list") {
        data.jobs = read_rows(&client, "job_catalogue.list", json!({})).await?;
    }
    if ctx.has_action("approval_policies.list") {
        data.approval_policies = read_rows(&client, "approval_policies.list", json!({})).await?;
    }
    if ctx.has_action("decision_policies.list") {
        data.decision_policies = read_rows(
            &client,
            "decision_policies.list",
            json!({ "page": { "limit": 50 } }),
        )
        .await?;
    }
    if ctx.has_action("refinements.list") {
        data.refinements = read_rows(
            &client,
            "refinements.list",
            json!({ "page": { "limit": 50 } }),
        )
        .await?;
    }
    if ctx.has_action("laya_configs.list") {
        data.laya_configs = read_rows(&client, "laya_configs.list", json!({})).await?;
    }
    if ctx.has_action("ladder.list") {
        data.ladder = read_rows(&client, "ladder.list", json!({ "page": { "limit": 50 } })).await?;
    }
    if ctx.has_action("job_authorities.get") {
        // One read returns the effective table for all five §6.7 meta-role columns; the queried
        // role names which stored overrides are echoed, not which effective cells return.
        let invocation = client
            .invoke(
                "job_authorities.get",
                json!({ "meta_role": "pm" }),
                InvokeOptions::default(),
            )
            .await?;
        if let Some(cells) = invocation.output.get("effective").and_then(Value::as_array) {
            data.authority_matrix = cells.clone();
        }
    }
    if ctx.has_action("authority.list") {
        data.authority_rows = read_rows(&client, "authority.list", json!({})).await?;
    }
    Ok(data)
}

/// Pivot `job_authorities.get`'s effective cells into one row per action, one column per
/// meta-role, plus the sources that decided the row.
fn authority_matrix_rows(cells: &[Value]) -> Vec<Value> {
    const ROLES: [(&str, &str); 5] = [
        ("pm", "PM"),
        ("coach", "Coach"),
        ("kata", "Kata"),
        ("delivery", "Delivery job"),
        ("ops", "Ops"),
    ];
    let mut grouped: BTreeMap<String, BTreeMap<String, bool>> = BTreeMap::new();
    let mut sources: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for cell in cells {
        let action = text(cell, "action");
        let role = text(cell, "meta_role");
        let allowed = cell
            .get("allowed")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let source = text(cell, "source");
        grouped
            .entry(action.clone())
            .or_default()
            .insert(role, allowed);
        let entry = sources.entry(action).or_default();
        if !entry.contains(&source) {
            entry.push(source);
        }
    }
    grouped
        .into_iter()
        .map(|(action, roles)| {
            let source_summary = sources
                .get(&action)
                .map(|items| items.join(", "))
                .unwrap_or_default();
            let mut row = serde_json::Map::new();
            row.insert("action".to_owned(), json!(action));
            for (key, _label) in ROLES {
                let value = match roles.get(key) {
                    Some(true) => "granted",
                    Some(false) => "withheld",
                    None => "—",
                };
                row.insert(key.to_owned(), json!(value));
            }
            row.insert("sources".to_owned(), json!(source_summary));
            Value::Object(row)
        })
        .collect()
}

/// A short hash/id for a monospace cell; `—` is preserved.
fn short(value: &str) -> String {
    if value == "—" || value.len() <= 14 {
        value.to_owned()
    } else {
        format!("{}…", &value[..14])
    }
}

/// The policy, refinement and laya pins a ladder decision carries.
fn decision_pins(row: &Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(id) = row.get("policy_id").and_then(Value::as_str) {
        let version = row
            .get("policy_version")
            .and_then(Value::as_i64)
            .map(|value| format!(" v{value}"))
            .unwrap_or_default();
        parts.push(format!("policy {}{version}", short(id)));
    }
    if let Some(id) = row.get("policy_refinement_id").and_then(Value::as_str) {
        let version = row
            .get("refinement_version")
            .and_then(Value::as_i64)
            .map(|value| format!(" v{value}"))
            .unwrap_or_default();
        parts.push(format!("refinement {}{version}", short(id)));
    }
    if let Some(id) = row.get("laya_config_id").and_then(Value::as_str) {
        let version = row
            .get("laya_config_version")
            .and_then(Value::as_i64)
            .map(|value| format!(" v{value}"))
            .unwrap_or_default();
        parts.push(format!("laya {}{version}", short(id)));
    }
    if parts.is_empty() {
        "—".to_owned()
    } else {
        parts.join(" · ")
    }
}

fn number(row: &Value, key: &str) -> f64 {
    row.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

/// The primary department name a catalogue position is placed in.
fn primary_department(job: &Value) -> String {
    let Some(departments) = job.get("departments").and_then(Value::as_array) else {
        return "—".to_owned();
    };
    departments
        .iter()
        .find(|row| {
            row.get("is_primary")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
        .or_else(|| departments.first())
        .map(|row| text(row, "name"))
        .unwrap_or_else(|| "—".to_owned())
}

#[component]
pub fn OrganisationScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let navigate = use_navigate();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let tab = RwSignal::new(organisation_tab(
        &query.get_untracked().get("tab").unwrap_or_default(),
    ));
    // The URL is the state in both directions: a tab click mirrors into `?tab=`, and a deep link
    // or back navigation sets the signal.
    Effect::new(move |_| {
        let value = tab.get();
        navigate(
            &format!("/organisation?tab={value}"),
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });
    Effect::new(move |_| {
        let query = query.get();
        let requested = organisation_tab(&query.get("tab").unwrap_or_default());
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="organisation-title">
            <header class="screen-head">
                <div>
                    <h1 id="organisation-title">"Organisation"</h1>
                    <p class="muted">"Industry → department(s) → job; the authority matrix, tenant approval policy, the decision ladder and the laya configuration that every run pins."</p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <nav class="tabs" role="tablist" aria-label="Organisation tabs" data-testid="organisation-tabs">
                {ORG_TABS
                    .into_iter()
                    .map(|(key, label)| {
                        let active = move || tab.get() == key;
                        view! {
                            <button
                                type="button"
                                class="tab"
                                role="tab"
                                class:selected=active
                                aria-selected=move || (tab.get() == key).to_string()
                                data-testid=format!("organisation-tab-{key}")
                                on:click=move |_| tab.set(key.to_owned())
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
                        <OrganisationBody tab=tab_key data=data refresh=retry/>
                    }.into_any(),
                }
            }}
        </section>
    }
}

#[component]
fn OrganisationBody(tab: String, data: OrgData, refresh: Callback<()>) -> impl IntoView {
    let performance_jobs = data.jobs.clone();
    match tab.as_str() {
        "approval-policies" => view! {
            <ApprovalPoliciesTab rows=data.approval_policies/>
        }
        .into_any(),
        "ladder" => view! {
            <DecisionLadderTab rows=data.ladder/>
        }
        .into_any(),
        "refinements" => view! {
            <RefinementsTab
                decision_policies=data.decision_policies
                refinements=data.refinements
                laya_configs=data.laya_configs
            />
        }
        .into_any(),
        "performance" => view! {
            <PerformanceTab jobs=performance_jobs/>
        }
        .into_any(),
        _ => view! {
            <AuthorityTab
                industries=data.industries
                departments=data.departments
                jobs=data.jobs
                authority_matrix=data.authority_matrix
                authority_rows=data.authority_rows
                refresh=refresh
            />
        }
        .into_any(),
    }
}

// ── Authority matrix ──────────────────────────────────────────────────────────────────────

#[component]
fn AuthorityTab(
    industries: Vec<Value>,
    departments: Vec<Value>,
    jobs: Vec<Value>,
    authority_matrix: Vec<Value>,
    authority_rows: Vec<Value>,
    refresh: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let matrix_rows = authority_matrix_rows(&authority_matrix);
    let department_name = {
        let departments = departments.clone();
        move |id: &str| -> String {
            departments
                .iter()
                .find(|row| text(row, "id") == id)
                .map(|row| text(row, "name"))
                .unwrap_or_else(|| "—".to_owned())
        }
    };
    let notice = RwSignal::new(Option::<String>::None);
    let dept_name = RwSignal::new(String::new());
    let dept_industry = RwSignal::new(String::new());
    let job_key = RwSignal::new(String::new());
    let job_title = RwSignal::new(String::new());
    let job_family = RwSignal::new("engineering".to_owned());
    let job_industry = RwSignal::new(String::new());
    let job_department = RwSignal::new(String::new());
    let policy_action = RwSignal::new(String::new());
    let policy_approval = RwSignal::new("required".to_owned());
    let policy_self = RwSignal::new("forbidden".to_owned());

    let create_department = move |_| {
        let ctx = ctx;
        let name = dept_name.get();
        let industry = dept_industry.get();
        let refresh = refresh;
        leptos::task::spawn_local(async move {
            let mut input = json!({ "name": name, "ordinal": 1, "is_primary": true });
            if !industry.is_empty() {
                input["industry_id"] = json!(industry);
            }
            match ctx
                .invoke("departments.create", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    notice.set(Some("Department created.".to_owned()));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };
    let create_position = move |_| {
        let ctx = ctx;
        let key = job_key.get();
        let title = job_title.get();
        let family = job_family.get();
        let industry = job_industry.get();
        let department = job_department.get();
        let refresh = refresh;
        leptos::task::spawn_local(async move {
            let input = json!({
                "job_key": key,
                "industry_id": industry,
                "family": family,
                "title": title,
                "definition": { "charter": title, "limits": { "max_iterations": 4 } },
                "departments": [{ "department_id": department, "ordinal": 1, "is_primary": true }],
            });
            match ctx
                .invoke("job_catalogue.create", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    notice.set(Some("Position created.".to_owned()));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };
    let set_policy = move |_| {
        let ctx = ctx;
        let action = policy_action.get();
        let approval = policy_approval.get();
        let self_approval = policy_self.get();
        let refresh = refresh;
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "approval_policies.set",
                    json!({ "action": action, "approval": approval, "self_approval": self_approval }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    notice.set(Some("Approval policy set.".to_owned()));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };

    view! {
        <h2 id="authority-matrix">"Authority matrix"</h2>
        <p class="muted">"The matrix is data — tenant_role_scope and the binding's authority — not branches in code."</p>
        {if !ctx.has_action("job_authorities.get") {
            view! { <p class="muted" role="note" data-testid="organisation-authority-gate">"job_authorities.get is not in this role's manifest, so the authority matrix is unavailable to your role."</p> }.into_any()
        } else if matrix_rows.is_empty() {
            view! { <Empty message="No authority matrix rows in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <div class="tablewrap">
                    <table class="table" data-testid="organisation-authority-matrix">
                        <thead><tr><th>"Action"</th><th>"PM"</th><th>"Coach"</th><th>"Kata"</th><th>"Delivery job"</th><th>"Ops"</th><th>"Source"</th></tr></thead>
                        <tbody>
                            {matrix_rows.into_iter().map(|row| view! {
                                <tr>
                                    <td class="mono">{text(&row, "action")}</td>
                                    <td>{text(&row, "pm")}</td>
                                    <td>{text(&row, "coach")}</td>
                                    <td>{text(&row, "kata")}</td>
                                    <td>{text(&row, "delivery")}</td>
                                    <td>{text(&row, "ops")}</td>
                                    <td class="muted">{text(&row, "sources")}</td>
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
                <p class="hint">"The matrix is the tenant's stored overrides over the compiled §6.7 defaults; every gate's required decisions and approver kinds are tenant-configured policy rows defaulting to human approval."</p>
            }.into_any()
        }}

        <h3>"Position authority rows"</h3>
        {if !ctx.has_action("authority.list") {
            view! { <p class="muted" role="note" data-testid="organisation-authority-rows-gate">"authority.list is not in this role's manifest, so the position authority rows are unavailable to your role."</p> }.into_any()
        } else if authority_rows.is_empty() {
            view! { <Empty message="No position authority rows in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="organisation-authority-rows">
                    <thead><tr><th>"Position"</th><th>"Action"</th><th>"Class"</th><th>"Allowed"</th><th>"Ceiling"</th></tr></thead>
                    <tbody>
                        {authority_rows.into_iter().map(|row| view! {
                            <tr>
                                <td class="mono">{short(&text(&row, "position_id"))}</td>
                                <td class="mono">{text(&row, "action")}</td>
                                <td>{text(&row, "decision_class")}</td>
                                <td>{if row.get("allowed").and_then(Value::as_bool).unwrap_or(false) { "yes" } else { "no" }}</td>
                                <td>{text(&row, "max_effect")}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <h2 id="spine">"Organisation spine"</h2>
        <div class="grid-3">
            <Tile label="Industries".to_owned() value=fmt_int(industries.len() as i64) detail="tenant rows".to_owned()/>
            <Tile label="Departments".to_owned() value=fmt_int(departments.len() as i64) detail="tenant rows".to_owned()/>
            <Tile label="Positions".to_owned() value=fmt_int(jobs.len() as i64) detail="catalogue rows".to_owned()/>
        </div>

        <h2 id="departments">"Departments"</h2>
        {if !ctx.has_action("departments.list") {
            view! { <p class="muted" role="note" data-testid="permission-absent">"departments.list is not in this role's manifest, so the departments are unavailable to your role."</p> }.into_any()
        } else if departments.is_empty() {
            view! { <Empty message="No departments in this tenant yet.".to_owned()/> }.into_any()
        } else {
            let department_name = department_name.clone();
            view! {
                <table class="table" data-testid="organisation-departments">
                    <thead><tr><th>"Name"</th><th>"Parent"</th><th>"Industry"</th><th>"Primary"</th><th>"Version"</th></tr></thead>
                    <tbody>
                        {departments.iter().map(|row| {
                            let parent = text(row, "parent_id");
                            let parent = if parent == "—" { parent } else { department_name(&parent) };
                            view! {
                                <tr>
                                    <td>{text(row, "name")}</td>
                                    <td>{parent}</td>
                                    <td class="mono">{text(row, "industry_id")}</td>
                                    <td>{if row.get("is_primary").and_then(Value::as_bool).unwrap_or(false) { "yes" } else { "no" }}</td>
                                    <td class="mono">{int(row, "version").to_string()}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <h2 id="industries">"Industries"</h2>
        {if !ctx.has_action("industries.list") {
            view! { <p class="muted" role="note" data-testid="permission-absent">"industries.list is not in this role's manifest, so the industries are unavailable to your role."</p> }.into_any()
        } else if industries.is_empty() {
            view! { <Empty message="No industries in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="organisation-industries">
                    <thead><tr><th>"Key"</th><th>"Name"</th><th>"Status"</th></tr></thead>
                    <tbody>
                        {industries.iter().map(|row| view! {
                            <tr>
                                <td class="mono">{text(row, "key")}</td>
                                <td>{text(row, "name")}</td>
                                <td><StatusPill status=text(row, "status")/></td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <h2 id="positions">"Catalogue positions"</h2>
        {if !ctx.has_action("job_catalogue.list") {
            view! { <p class="muted" role="note" data-testid="permission-absent">"job_catalogue.list is not in this role's manifest, so the catalogue positions are unavailable to your role."</p> }.into_any()
        } else if jobs.is_empty() {
            view! { <Empty message="No catalogue positions in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="organisation-jobs">
                    <thead><tr><th>"Key"</th><th>"Title"</th><th>"Family"</th><th>"Status"</th><th>"Departments"</th></tr></thead>
                    <tbody>
                        {jobs.iter().map(|row| view! {
                            <tr>
                                <td class="mono">{text(row, "key")}</td>
                                <td>{text(row, "title")}</td>
                                <td>{text(row, "family")}</td>
                                <td><StatusPill status=text(row, "status")/></td>
                                <td>{fmt_int(count(row, "departments") as i64)}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <RequestsPanel/>

        <h2 id="create">"Create"</h2>
        <div class="panel">
            <h3>"Department"</h3>
            <label class="field">
                <span>"Name"</span>
                <input class="input" placeholder="Delivery"
                    on:input=move |event| dept_name.set(event_target_value(&event))/></label>
            <label class="field">
                <span>"Industry"</span>
                <select class="input" on:change=move |event| dept_industry.set(event_target_value(&event))>
                    <option value="">"No industry"</option>
                    {industries.iter().map(|row| {
                        let id = text(row, "id");
                        let label = text(row, "name");
                        view! { <option value=id>{label}</option> }
                    }).collect_view()}
                </select></label>
            <button class="btn" disabled=move || dept_name.get().trim().is_empty()
                on:click=create_department>"Create department"</button>

            <h3>"Catalogue position"</h3>
            <label class="field">
                <span>"Job key"</span>
                <input class="input mono" placeholder="backend_engineer"
                    on:input=move |event| job_key.set(event_target_value(&event))/></label>
            <label class="field">
                <span>"Title"</span>
                <input class="input" placeholder="Backend engineer"
                    on:input=move |event| job_title.set(event_target_value(&event))/></label>
            <label class="field">
                <span>"Family"</span>
                <input class="input mono" placeholder="engineering"
                    on:input=move |event| job_family.set(event_target_value(&event))/></label>
            <label class="field">
                <span>"Industry"</span>
                <select class="input" on:change=move |event| job_industry.set(event_target_value(&event))>
                    <option value="">"Choose an industry"</option>
                    {industries.iter().map(|row| {
                        let id = text(row, "id");
                        let label = text(row, "name");
                        view! { <option value=id>{label}</option> }
                    }).collect_view()}
                </select></label>
            <label class="field">
                <span>"Department"</span>
                <select class="input" on:change=move |event| job_department.set(event_target_value(&event))>
                    <option value="">"Choose a department"</option>
                    {departments.iter().map(|row| {
                        let id = text(row, "id");
                        let label = text(row, "name");
                        view! { <option value=id>{label}</option> }
                    }).collect_view()}
                </select></label>
            <button class="btn"
                disabled=move || job_key.get().trim().is_empty()
                    || job_title.get().trim().is_empty()
                    || job_industry.get().is_empty()
                    || job_department.get().is_empty()
                on:click=create_position>"Create position"</button>

            <h3>"Approval policy (the authority matrix)"</h3>
            <label class="field">
                <span>"Action"</span>
                <input class="input mono" placeholder="cards.archive"
                    on:input=move |event| policy_action.set(event_target_value(&event))/></label>
            <label class="field">
                <span>"Approval"</span>
                <select class="input" on:change=move |event| policy_approval.set(event_target_value(&event))>
                    <option value="required">"required"</option>
                </select></label>
            <p class="hint">"An earned waiver (auto approver, typed conditions, future expiry) is
            set through the approval-gated policy action; a bare waiver is refused (SPEC §6.4)."</p>
            <label class="field">
                <span>"Self approval"</span>
                <select class="input" on:change=move |event| policy_self.set(event_target_value(&event))>
                    <option value="forbidden">"forbidden"</option>
                    <option value="allowed">"allowed"</option>
                </select></label>
            <button class="btn" disabled=move || policy_action.get().trim().is_empty()
                on:click=set_policy>"Set policy"</button>

            {move || notice.get().map(|text| view! {
                <p class="notice" role="alert">{text}</p>
            })}
        </div>
    }
}

// ── Approval policies ─────────────────────────────────────────────────────────────────────

#[component]
fn ApprovalPoliciesTab(rows: Vec<Value>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    view! {
        <h2 id="approval-policies">"Approval policies"</h2>
        <p class="muted">"Dual control is required_decisions ≥ 2 with distinct approvers; the executor, assignee or requester cannot approve the gate that judges their work."</p>
        {if !ctx.has_action("approval_policies.list") {
            view! { <p class="muted" role="note" data-testid="organisation-approval-policies-gate">"approval_policies.list is not in this role's manifest, so the approval policies are unavailable to your role."</p> }.into_any()
        } else if rows.is_empty() {
            view! { <Empty message="No approval policies in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <div class="tablewrap">
                    <table class="table" data-testid="organisation-approval-policies">
                        <thead><tr><th>"Action"</th><th>"Approval"</th><th>"Self approval"</th><th>"Approver kind"</th><th>"Required decisions"</th><th>"Expiry"</th><th>"Conditions"</th></tr></thead>
                        <tbody>
                            {rows.into_iter().map(|row| view! {
                                <tr>
                                    <td class="mono">{text(&row, "action")}</td>
                                    <td><StatusPill status=text(&row, "approval")/></td>
                                    <td>{text(&row, "self_approval")}</td>
                                    <td>{text(&row, "approver_kind")}</td>
                                    <td class="num">{int(&row, "required_decisions").to_string()}</td>
                                    <td class="mono">{text(&row, "expires_at")}</td>
                                    <td class="mono">{row.get("conditions").map(|value| if value.is_null() { "—".to_owned() } else { value.to_string() }).unwrap_or_else(|| "—".to_owned())}</td>
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            }.into_any()
        }}
    }
}

// ── Decision ladder and decision ledger ───────────────────────────────────────────────────

#[component]
fn DecisionLadderTab(rows: Vec<Value>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    view! {
        <h2 id="decision-ladder">"Decision ladder"</h2>
        <section class="panel" data-testid="organisation-ladder-rungs">
            <h3>"L0 · RULE"</h3>
            <p class="muted">"Deterministic: state transitions, WIP limits, WSJF arithmetic, thresholds, policy checks and acceptance — the row plus action_invocation."</p>
            <h3>"L1 · LAYA"</h3>
            <p class="muted">"Calibrated choice: triage, routing, job selection, remedy, severity, priority band, gate pre-check — a decision row with answer, probabilities and confidence."</p>
            <h3>"L2 · GENERATION"</h3>
            <p class="muted">"LLM draft: drafts, patches, narratives and candidate procedures — an inference_call plus a draft artefact. No path to a state transition."</p>
            <h3>"L3 · HUMAN"</h3>
            <p class="muted">"Approval: every gate, override and irreversible action — an approval plus approval_decision with decided_by_kind and via."</p>
            <p class="hint">"The hard rule: L2 has no path to a state transition. A generated output is a draft artefact; applying it is an action, and the action's gate is L1/L3."</p>
        </section>

        <h3 id="decision-ledger">"Decision ledger"</h3>
        {if !ctx.has_action("ladder.list") {
            view! { <p class="muted" role="note" data-testid="organisation-ladder-gate">"ladder.list is not in this role's manifest, so the decision ledger is unavailable to your role."</p> }.into_any()
        } else if rows.is_empty() {
            view! { <Empty message="No ladder decisions in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <div class="tablewrap">
                    <table class="table" data-testid="organisation-decision-ledger">
                        <thead><tr><th>"Case"</th><th>"Answer"</th><th>"Confidence"</th><th>"Probabilities"</th><th>"Policy / refinement / laya"</th><th>"Latency"</th><th>"Input hash"</th><th>"Outcome"</th></tr></thead>
                        <tbody>
                            {rows.into_iter().map(|row| {
                                let confidence = row
                                    .get("confidence")
                                    .and_then(Value::as_f64)
                                    .map(|value| format!("{value:.2}"))
                                    .unwrap_or_else(|| "—".to_owned());
                                let probabilities = match row.get("probabilities") {
                                    Some(Value::Object(map)) if !map.is_empty() => {
                                        Value::Object(map.clone()).to_string()
                                    }
                                    _ => "—".to_owned(),
                                };
                                let latency = row
                                    .get("latency_ms")
                                    .and_then(Value::as_i64)
                                    .map(|value| format!("{value} ms"))
                                    .unwrap_or_else(|| "—".to_owned());
                                let pins = decision_pins(&row);
                                view! {
                                    <tr>
                                        <td><span class="mono">{text(&row, "kind")}</span>{" · "}<strong>{text(&row, "rung")}</strong><br/><small>{text(&row, "question")}</small></td>
                                        <td>{text(&row, "answer")}</td>
                                        <td class="num">{confidence}</td>
                                        <td class="mono">{probabilities}</td>
                                        <td class="mono">{pins}</td>
                                        <td class="num">{latency}</td>
                                        <td class="mono" title=text(&row, "input_hash")>{short(&text(&row, "input_hash"))}</td>
                                        <td><StatusPill status=text(&row, "outcome")/></td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            }.into_any()
        }}
    }
}

// ── Refinements and laya config ───────────────────────────────────────────────────────────

#[component]
fn RefinementsTab(
    decision_policies: Vec<Value>,
    refinements: Vec<Value>,
    laya_configs: Vec<Value>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let laya_count = laya_configs.len();
    view! {
        <h2 id="refinements">"Refinements & laya config"</h2>
        <p class="muted">"A refinement overrides the threshold or rule, the fail action and optionally the laya inference config. It is versioned; changing one is a gated policy change. Every decision pins the refinement version it used."</p>

        <h3 id="decision-policies">"Decision policies"</h3>
        {if !ctx.has_action("decision_policies.list") {
            view! { <p class="muted" role="note" data-testid="organisation-decision-policies-gate">"decision_policies.list is not in this role's manifest, so the decision policies are unavailable to your role."</p> }.into_any()
        } else if decision_policies.is_empty() {
            view! { <Empty message="No decision policies in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="organisation-decision-policies">
                    <thead><tr><th>"Kind"</th><th>"Gate"</th><th>"Threshold"</th><th>"Fail policy"</th><th>"Action"</th><th>"Version"</th></tr></thead>
                    <tbody>
                        {decision_policies.iter().map(|row| view! {
                            <tr>
                                <td>{text(row, "kind")}</td>
                                <td class="mono">{text(row, "gate")}</td>
                                <td class="mono">{row.get("threshold").map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned())}</td>
                                <td>{text(row, "fail_policy")}</td>
                                <td>{text(row, "action")}</td>
                                <td class="mono">{int(row, "version").to_string()}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <h3 id="refinement-rows">"Refinements"</h3>
        {if !ctx.has_action("refinements.list") {
            view! { <p class="muted" role="note" data-testid="organisation-refinements-gate">"refinements.list is not in this role's manifest, so the refinements are unavailable to your role."</p> }.into_any()
        } else if refinements.is_empty() {
            view! { <Empty message="No refinements in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="organisation-refinements">
                    <thead><tr><th>"Policy"</th><th>"Threshold override"</th><th>"Fail action"</th><th>"Laya config"</th><th>"Version"</th></tr></thead>
                    <tbody>
                        {refinements.iter().map(|row| view! {
                            <tr>
                                <td class="mono">{text(row, "policy_id")}</td>
                                <td class="mono">{row.get("threshold_override").map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned())}</td>
                                <td>{text(row, "fail_action")}</td>
                                <td class="mono">{text(row, "laya_config_id")}</td>
                                <td class="mono">{int(row, "version").to_string()}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <h3 id="laya-configs">"Laya inference config"</h3>
        {if !ctx.has_action("laya_configs.list") {
            view! { <p class="muted" role="note" data-testid="organisation-laya-gate">"laya_configs.list is not in this role's manifest, so the laya configuration is unavailable to your role."</p> }.into_any()
        } else if laya_configs.is_empty() {
            view! { <Empty message="No laya configurations in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <p class="muted">{format!("{laya_count} laya configuration row(s) readable for this principal.")}</p>
                <table class="table" data-testid="organisation-laya-configs">
                    <thead><tr><th>"Id"</th><th>"Model ref"</th><th>"Params"</th><th>"Timeout (ms)"</th><th>"Version"</th></tr></thead>
                    <tbody>
                        {laya_configs.into_iter().map(|row| view! {
                            <tr>
                                <td class="mono">{short(&text(&row, "id"))}</td>
                                <td class="mono">{text(&row, "model_ref")}</td>
                                <td class="mono">{row.get("params").map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned())}</td>
                                <td class="num">{int(&row, "timeout_ms").to_string()}</td>
                                <td class="mono">{int(&row, "version").to_string()}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}
    }
}

// ── Job performance ───────────────────────────────────────────────────────────────────────

/// `metrics.usage` at level `job` returns `{level, rows}`, not the `{items}` page the shared
/// reader expects.
async fn load_performance(ctx: AppCtx) -> Result<Vec<Value>, ApiError> {
    if !ctx.has_action("metrics.usage") {
        return Ok(Vec::new());
    }
    let client = ctx.client();
    let invocation = client
        .invoke(
            "metrics.usage",
            json!({ "level": "job" }),
            InvokeOptions::default(),
        )
        .await?;
    Ok(invocation
        .output
        .get("rows")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

#[component]
fn PerformanceTab(jobs: Vec<Value>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let usage = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load_performance(ctx).await }
    });
    let retry = Callback::new(move |_| usage.refetch());

    view! {
        <h2 id="job-performance">"Job performance"</h2>
        <p class="muted">"Computed from execution rows, never stored as opinion. Cost is the same derivation the API serves; the run inspector drills to step and tool call."</p>

        <h3 id="job-performance-usage">"Execution rows by job binding"</h3>
        {if !ctx.has_action("metrics.usage") {
            view! { <p class="muted" role="note" data-testid="organisation-performance-usage-gate">"metrics.usage is not in this role's manifest, so the job performance metrics are unavailable to your role."</p> }.into_any()
        } else {
            view! {
                {move || match usage.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(rows)) if rows.is_empty() => view! {
                        <Empty message="No job execution rows in this tenant yet.".to_owned()/>
                    }.into_any(),
                    Some(Ok(rows)) => view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="organisation-performance">
                                <thead><tr><th>"Binding"</th><th>"Calls"</th><th>"Tool calls"</th><th>"Tokens"</th><th>"Cost"</th><th>"Runs"</th></tr></thead>
                                <tbody>
                                    {rows.into_iter().map(|row| {
                                        let key = text(&row, "key");
                                        let cost = number(&row, "cost_usd") + number(&row, "tool_cost_usd");
                                        view! {
                                            <tr>
                                                <td class="mono">{if key == "unattributed" { key } else { short(&key) }}</td>
                                                <td class="num">{fmt_int(int(&row, "calls"))}</td>
                                                <td class="num">{fmt_int(int(&row, "tool_calls"))}</td>
                                                <td class="num">{fmt_int(int(&row, "tokens"))}</td>
                                                <td class="num">{format!("${cost:.4}")}</td>
                                                <td class="num">{fmt_int(int(&row, "runs"))}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any(),
                }}
            }.into_any()
        }}

        <h3 id="job-performance-positions">"Catalogue positions"</h3>
        {if !ctx.has_action("job_catalogue.list") {
            view! { <p class="muted" role="note" data-testid="organisation-performance-jobs-gate">"job_catalogue.list is not in this role's manifest, so the job performance positions are unavailable to your role."</p> }.into_any()
        } else if jobs.is_empty() {
            view! { <Empty message="No catalogue positions in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <div class="tablewrap">
                    <table class="table" data-testid="organisation-performance-jobs">
                        <thead><tr><th>"Job"</th><th>"Department"</th><th>"Family"</th><th>"Status"</th></tr></thead>
                        <tbody>
                            {jobs.iter().map(|row| view! {
                                <tr>
                                    <td><strong>{text(row, "title")}</strong> <small class="mono">{text(row, "key")}</small></td>
                                    <td>{primary_department(row)}</td>
                                    <td>{text(row, "family")}</td>
                                    <td><StatusPill status=text(row, "status")/></td>
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            }.into_any()
        }}

        <p class="muted"><A href="/metering">"Open metering"</A></p>
        <p class="hint">"A job may lower a limit at run time, never raise it. The resolved {job_key, release_hash, procedure_ref, model_ref, allowed_actions} travels in the run's input hash."</p>
    }
}

// ── collaboration requests (conveyor#1702 D4) ────────────────────────────────────────────

/// A sheet opened from this panel: the action plus the values the row pre-binds.
#[derive(Clone, Debug)]
struct SheetOpen {
    action: String,
    binding: Option<RecordBinding>,
}

/// The structured request layer: one seat asks another for a review, a consultation, a handoff
/// or a co-assignment; the addressee's verdict is the only answer. Reads the server's rows.
#[component]
fn RequestsPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    // One page of the collaboration list: its rows and the cursor that continues them.
    // `collaboration.list` pages (conveyor#1810); a page is never a total, so the envelope's
    // `next_cursor` is carried to the Load more control rather than dropped.
    let requests = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("collaboration.list") {
                return Ok((Vec::<Value>::new(), None));
            }
            let invocation = client
                .invoke(
                    "collaboration.list",
                    json!({ "limit": 50 }),
                    InvokeOptions::default(),
                )
                .await?;
            let page: Page<Value> = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("collaboration requests: {error}")))?;
            Ok((page.items, page.next_cursor))
        }
    });
    // Page one is the resource; every "Load more" page lands in `more`. A refetch of page one
    // invalidates the pages appended after it, because the cursor they continued from is gone.
    let more = RwSignal::new(Vec::<Value>::new());
    let cursor = RwSignal::new(None::<String>);
    // Invalidates an in-flight "Load more" when page one is re-read: the cursor it continued is gone.
    let generation = RwSignal::new(0u64);
    let loading_more = RwSignal::new(false);
    Effect::new(move |_| {
        if let Some(Ok((_, next_cursor))) = requests.get() {
            more.set(Vec::new());
            cursor.set(next_cursor);
            generation.update(|g| *g += 1);
        }
    });
    let retry = Callback::new(move |_| requests.refetch());
    let sheet = RwSignal::new(None::<SheetOpen>);
    let refresh_all = Callback::new(move |_| requests.refetch());
    let load_more: Callback<()> = Callback::new(move |_| {
        let Some(after) = cursor.get_untracked() else {
            return;
        };
        if loading_more.get_untracked() {
            return;
        }
        let started_at = generation.get_untracked();
        loading_more.set(true);
        leptos::task::spawn_local(async move {
            let client = ctx.client();
            let input = json!({ "limit": 50, "cursor": after });
            match client
                .invoke("collaboration.list", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    match serde_json::from_value::<Page<Value>>(invocation.output).map_err(
                        |error| ApiError::Network(format!("collaboration requests: {error}")),
                    ) {
                        Ok(page) => {
                            // Page one moved on: drop this stale page rather than append it.
                            if generation.get_untracked() == started_at {
                                more.update(|rows| rows.extend(page.items));
                                cursor.set(page.next_cursor);
                            }
                        }
                        Err(error) => ctx.report(&error),
                    }
                }
                Err(error) => ctx.report(&error),
            }
            loading_more.set(false);
        });
    });

    view! {
        <section>
            <div class="panel-head">
                <h2>"Collaboration requests"</h2>
                {move || ctx.has_action("collaboration.request").then(|| view! {
                    <button
                        class="btn"
                        data-testid="request-collaboration"
                        on:click=move |_| sheet.set(Some(SheetOpen {
                            action: "collaboration.request".to_owned(),
                            binding: None,
                        }))
                    >"Request collaboration"</button>
                })}
            </div>
            {move || if !ctx.has_action("collaboration.list") {
                view! {
                    <p class="muted" role="note">
                        "collaboration.list is not in this role's manifest, so the requests are unavailable to your role."
                    </p>
                }.into_any()
            } else {
                match requests.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok((rows, _))) if rows.is_empty() => view! {
                        <Empty message="No collaboration request in this tenant yet.".to_owned()/>
                    }.into_any(),
                    Some(Ok((rows, _))) => {
                        let mut rendered = rows;
                        rendered.extend(more.get());
                        view! {
                            <table class="table" data-testid="organisation-requests">
                                <thead>
                                    <tr>
                                        <th>"Kind"</th><th>"From seat"</th><th>"To seat"</th>
                                        <th>"Subject"</th><th>"Verdict"</th><th>"Version"</th><th></th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rendered.into_iter().map(|row| {
                                        let answer = text(&row, "id");
                                        let show_answer = ctx.has_action("collaboration.answer");
                                        view! {
                                            <tr>
                                                <td>{text(&row, "kind")}</td>
                                                <td class="mono">{text(&row, "from_position_id")}</td>
                                                <td class="mono">{text(&row, "to_position_id")}</td>
                                                <td class="mono">
                                                    {format!("{} {}", text(&row, "subject_kind"), text(&row, "subject_id"))}
                                                </td>
                                                <td>{text(&row, "verdict")}</td>
                                                <td class="num">{int(&row, "version").to_string()}</td>
                                                <td>
                                                    {show_answer.then(|| view! {
                                                        <button
                                                            class="btn small"
                                                            data-testid="answer-request"
                                                            on:click=move |_| sheet.set(Some(SheetOpen {
                                                                action: "collaboration.answer".to_owned(),
                                                                binding: Some(RecordBinding {
                                                                    fields: vec![("id".to_owned(), answer.clone())],
                                                                    version: Signal::stored(None),
                                                                }),
                                                            }))
                                                        >"Answer"</button>
                                                    })}
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                            <div class="filterbar" style="margin-top:8px">
                                {move || cursor.get().is_some().then(|| view! {
                                    <button
                                        class="btn small"
                                        on:click=move |_| load_more.run(())
                                        disabled=move || loading_more.get()
                                    >
                                        {move || if loading_more.get() { "Loading…" } else { "Load more" }}
                                    </button>
                                })}
                            </div>
                        }.into_any()
                    },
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
                                on_refresh=Some(refresh_all)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </section>
    }
}
