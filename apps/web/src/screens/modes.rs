//! Modes — the autonomy console's dial over the seven default capability domains (#2377 U2).
//!
//! Every read is an existing action: `capability_domains.list` (the seven default domains),
//! `capabilities.list` (the capability definitions and their covered actions),
//! `programmes.list` (the override scopes), `authority.autonomy` (the derived five-way mode for
//! the tenant and each programme scope) and `audit.list` (the last dial changes). Nothing is
//! stored twice: Prohibited comes from an explicit deny and Off/Assist/Approval/Automatic are
//! derived by `authority.autonomy` from the stored ceiling and the grant above `write`. Only the
//! four stored ceilings are settable, through `authority.autonomy_set` and the console's one
//! destructive gate path. A dialled capability's domain is shown, including `operations` for the
//! tenants that have it (D12 ruling 16).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::approvals::{Destructive, run_destructive};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, age, fmt_int, short_id};
use crate::evidence::{EvidenceDialog, GateEvidence};
use crate::screens::v2_data::{rows, text};
use crate::state::AppCtx;

/// The five-way dial, derived — never stored as a second copy.
const DIAL_MODES: [(&str, &str); 5] = [
    ("prohibited", "Prohibited"),
    ("off", "Off"),
    ("assist", "Assist"),
    ("approval", "Approval"),
    ("automatic", "Automatic"),
];

/// The four ceilings `capability_autonomy.ceiling` accepts.
const SETTABLE_CEILINGS: [(&str, &str); 4] = [
    ("off", "Off"),
    ("assist", "Assist"),
    ("approval", "Approval"),
    ("automatic", "Automatic"),
];

fn mode_tone(mode: &str) -> &'static str {
    match mode {
        "automatic" => "ok",
        "approval" => "wait",
        "assist" => "run",
        "prohibited" => "bad",
        _ => "muted",
    }
}

fn as_timestamp(row: &Value, key: &str) -> Option<DateTime<Utc>> {
    row.get(key)
        .cloned()
        .and_then(|value| serde_json::from_value::<DateTime<Utc>>(value).ok())
}

fn scope_key(capability_id: &str, programme_id: &str) -> String {
    format!("{capability_id}|{programme_id}")
}

#[derive(Clone, Debug, Default)]
struct ModesData {
    domains: Vec<Value>,
    capabilities: Vec<Value>,
    programmes: Vec<Value>,
    /// `authority.autonomy` output keyed by `scope_key(capability_id, programme_id)`.
    modes: HashMap<String, Value>,
    last_changes: Vec<Value>,
    domains_read: bool,
    capabilities_read: bool,
    programmes_read: bool,
    autonomy_read: bool,
    audit_read: bool,
}

async fn load(ctx: AppCtx) -> Result<ModesData, ApiError> {
    let client = ctx.client();
    let mut data = ModesData::default();

    if ctx.has_action("capability_domains.list") {
        let output = client
            .invoke(
                "capability_domains.list",
                json!({}),
                InvokeOptions::default(),
            )
            .await?
            .output;
        data.domains = rows(&output);
        data.domains_read = true;
    }
    if ctx.has_action("capabilities.list") {
        let output = client
            .invoke(
                "capabilities.list",
                json!({ "limit": 200 }),
                InvokeOptions::default(),
            )
            .await?
            .output;
        data.capabilities = rows(&output);
        data.capabilities_read = true;
    }
    if ctx.has_action("programmes.list") {
        let output = client
            .invoke(
                "programmes.list",
                json!({ "limit": 200 }),
                InvokeOptions::default(),
            )
            .await?
            .output;
        data.programmes = rows(&output);
        data.programmes_read = true;
    }

    if ctx.has_action("authority.autonomy") {
        data.autonomy_read = true;
        let programme_ids: Vec<String> = data
            .programmes
            .iter()
            .filter_map(|programme| {
                programme
                    .get("id")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .collect();
        for capability in &data.capabilities {
            let Some(capability_id) = capability.get("id").and_then(Value::as_str) else {
                continue;
            };
            let mut scopes: Vec<String> = vec![String::new()];
            scopes.extend(programme_ids.iter().cloned());
            for programme_id in scopes {
                let mut input = json!({ "capability_id": capability_id });
                if !programme_id.is_empty() {
                    input["programme_id"] = Value::String(programme_id.clone());
                }
                if let Ok(invocation) = client
                    .invoke("authority.autonomy", input, InvokeOptions::default())
                    .await
                {
                    data.modes
                        .insert(scope_key(capability_id, &programme_id), invocation.output);
                }
            }
        }
    }

    if ctx.has_action("audit.list") {
        data.audit_read = true;
        if let Ok(invocation) = client
            .invoke(
                "audit.list",
                json!({ "limit": 100 }),
                InvokeOptions::default(),
            )
            .await
        {
            data.last_changes = rows(&invocation.output)
                .into_iter()
                .filter(|row| {
                    let action = text(row, "action");
                    matches!(
                        action.as_str(),
                        "authority.autonomy_set" | "authority.halt_set"
                    )
                })
                .collect();
        }
    }
    Ok(data)
}

#[component]
pub fn ModesScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let retry = Callback::new(move |_| data.refetch());
    let notice = RwSignal::new(Option::<String>::None);
    let scope = RwSignal::new(String::new());
    let can_set = ctx.has_action("authority.autonomy_set") && ctx.has_action("approvals.request");
    // The dial button arms the evidence dialog with the capability and ceiling; the dialog's
    // confirm sends the gate request carrying typed evidence or the explicit audited waiver.
    let pending = RwSignal::new(Option::<(String, String, String)>::None);

    let set_ceiling = Callback::new(
        move |(capability_id, programme_id, ceiling): (String, String, String)| {
            pending.set(Some((capability_id, programme_id, ceiling)));
        },
    );

    view! {
        <section class="screen" aria-labelledby="modes-title">
            <header class="screen-head">
                <div>
                    <h1 id="modes-title">"Modes"</h1>
                    <p class="muted">
                        "The five-way autonomy dial over the seven default capability domains. Prohibited is derived from an explicit deny; Off/Assist/Approval/Automatic are derived by authority.autonomy from the stored ceiling and the grant above write."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || notice.get().map(|message| view! {
                <p class="notice" role="status">{message}</p>
            })}
            {move || match data.get() {
                None => view! { <p class="muted">"Loading the capability domains…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => view! {
                    <ModesBody data=data scope=scope set_ceiling=set_ceiling can_set=can_set/>
                }.into_any(),
            }}
            {move || pending.get().map(|(capability_id, programme_id, ceiling)| {
                let ctx_now = ctx;
                view! {
                    <EvidenceDialog
                        title="Set the autonomy ceiling".to_owned()
                        action="authority.autonomy_set".to_owned()
                        on_confirm=Callback::new(move |evidence: GateEvidence| {
                            let ctx = ctx_now;
                            pending.set(None);
                            let mut input = json!({
                                "capability_id": capability_id.clone(),
                                "ceiling": ceiling.clone(),
                            });
                            if !programme_id.is_empty() {
                                input["programme_id"] = Value::String(programme_id.clone());
                            }
                            run_destructive(
                                ctx,
                                "authority.autonomy_set",
                                input,
                                evidence,
                                InvokeOptions::default(),
                                move |outcome: Destructive| {
                                    match outcome {
                                        Destructive::Done => notice.set(Some("Autonomy ceiling saved.".to_owned())),
                                        Destructive::Waiting { approval_id } => notice.set(Some(format!(
                                            "Waiting for approval — someone else must decide gate {}.",
                                            short_id(Some(&approval_id))
                                        ))),
                                        Destructive::Failed(error) => notice.set(Some(error.to_string())),
                                    }
                                    data.refetch();
                                },
                                || {},
                            );
                        })
                        on_cancel=Callback::new(move |_: ()| pending.set(None))
                    />
                }
            })}
        </section>
    }
}

#[component]
fn ModesBody(
    data: ModesData,
    scope: RwSignal<String>,
    set_ceiling: Callback<(String, String, String)>,
    can_set: bool,
) -> impl IntoView {
    let domains_read = data.domains_read;
    let capabilities_read = data.capabilities_read;
    let programmes_read = data.programmes_read;
    let autonomy_read = data.autonomy_read;
    let audit_read = data.audit_read;
    let domains = data.domains;
    let capabilities = data.capabilities;
    let programmes = data.programmes;
    let modes = data.modes;
    let last_changes = data.last_changes;

    let mut domain_labels: HashMap<String, String> = HashMap::new();
    for domain in &domains {
        if let Some(id) = domain.get("id").and_then(Value::as_str) {
            domain_labels.insert(
                id.to_owned(),
                format!("{} ({})", text(domain, "label"), text(domain, "code")),
            );
        }
    }
    let mut capability_counts: HashMap<String, usize> = HashMap::new();
    for capability in &capabilities {
        if let Some(domain_id) = capability.get("domain_id").and_then(Value::as_str) {
            *capability_counts.entry(domain_id.to_owned()).or_insert(0) += 1;
        }
    }
    let programme_choices: Vec<(String, String)> = programmes
        .iter()
        .map(|programme| {
            (
                programme
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                programme
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("programme")
                    .to_owned(),
            )
        })
        .collect();
    let programme_choices_for_select = programme_choices.clone();
    let programme_choices_for_rows = programme_choices.clone();
    let domain_count = domains.len();
    let capability_count = capabilities.len();
    let programme_count = programmes.len();
    let domains_for_table = domains.clone();
    let capabilities_for_table = capabilities.clone();
    let domain_labels_for_table = domain_labels;
    let modes_for_table = modes.clone();

    view! {
        <div class="grid-3">
            <Tile label="Domains".to_owned() value=fmt_int(domain_count as i64) detail="capability domains".to_owned()/>
            <Tile label="Capabilities".to_owned() value=fmt_int(capability_count as i64) detail="definitions in scope".to_owned()/>
            <Tile label="Programmes".to_owned() value=fmt_int(programme_count as i64) detail="override scopes".to_owned()/>
        </div>

        <section class="panel" data-testid="modes-domains">
            <div class="ph"><span>"Domains"</span><span class="muted">"nine per tenant"</span></div>
            {if !domains_read {
                view! {
                    <Empty message="capability_domains.list is not in this role's manifest.".to_owned()/>
                }.into_any()
            } else if domains_for_table.is_empty() {
                view! { <Empty message="No capability domain in this tenant yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table">
                        <thead><tr><th>"Code"</th><th>"Label"</th><th>"Capabilities"</th><th>"Updated"</th></tr></thead>
                        <tbody>
                            {domains_for_table.into_iter().map(|domain| {
                                let id = text(&domain, "id");
                                let capabilities_here = capability_counts.get(&id).copied().unwrap_or(0);
                                let updated = as_timestamp(&domain, "updated_at")
                                    .map(|at| age(Some(at)))
                                    .unwrap_or_else(|| "—".to_owned());
                                view! {
                                    <tr>
                                        <td class="mono">{text(&domain, "code")}</td>
                                        <td>{text(&domain, "label")}</td>
                                        <td class="num">{fmt_int(capabilities_here as i64)}</td>
                                        <td>{updated}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any()
            }}
        </section>

        <section class="panel" data-testid="modes-scope">
            <div class="ph"><span>"Scope"</span><span class="muted">"tenant default or a programme override"</span></div>
            {if !programmes_read {
                view! {
                    <Empty message="programmes.list is not in this role's manifest; programme overrides are not shown.".to_owned()/>
                }.into_any()
            } else {
                view! {
                    <div class="filterbar">
                        <label class="filter">
                            <span>"Dial scope"</span>
                            <select
                                aria-label="Dial scope"
                                on:change=move |event| scope.set(event_target_value(&event))
                            >
                                <option value="">"Tenant default"</option>
                                {programme_choices_for_select.into_iter().map(|(id, name)| view! {
                                    <option value=id.clone()>{format!("{name} (programme override)")}</option>
                                }).collect_view()}
                            </select>
                        </label>
                    </div>
                    {if programme_choices.is_empty() {
                        view! { <p class="muted">"This tenant has no programme yet; only the tenant ceiling applies."</p> }.into_any()
                    } else {
                        view! { <p class="muted">"A programme ceiling is stored on the programme scope only and falls back to the tenant ceiling when unset."</p> }.into_any()
                    }}
                }.into_any()
            }}
        </section>

        <section class="panel" data-testid="modes-capabilities">
            <div class="ph"><span>"Capabilities"</span><span class="muted">"dial state, covered actions and last change"</span></div>
            {move || {
                if !capabilities_read {
                    return view! {
                        <Empty message="capabilities.list is not in this role's manifest.".to_owned()/>
                    }.into_any();
                }
                if !autonomy_read {
                    return view! {
                        <Empty message="authority.autonomy is not in this role's manifest; the dial state cannot be derived.".to_owned()/>
                    }.into_any();
                }
                let selected = scope.get();
                let caps = capabilities_for_table.clone();
                if caps.is_empty() {
                    return view! {
                        <Empty message="No capability in this tenant yet. Provisioning creates the starter set.".to_owned()/>
                    }.into_any();
                }
                let rows_view = caps.into_iter().map(|capability| {
                    let cap_id = capability.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
                    let code = text(&capability, "code");
                    let domain_id = capability.get("domain_id").and_then(Value::as_str).unwrap_or_default().to_owned();
                    let domain_label = domain_labels_for_table.get(&domain_id).cloned().unwrap_or_else(|| "—".to_owned());
                    let patterns: Vec<String> = capability
                        .get("action_patterns")
                        .and_then(Value::as_array)
                        .map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                        .unwrap_or_default();
                    let covered = if patterns.is_empty() { "(none)".to_owned() } else { patterns.join(", ") };
                    let mode_value = modes_for_table
                        .get(&scope_key(&cap_id, &selected))
                        .cloned()
                        .unwrap_or(Value::Null);
                    let mode_text = mode_value.get("mode").and_then(Value::as_str).unwrap_or("unknown").to_owned();
                    let decided_by = mode_value.get("decided_by").and_then(Value::as_str).unwrap_or("—").to_owned();
                    let ceiling = mode_value.get("ceiling").and_then(Value::as_str).unwrap_or("—").to_owned();
                    let mut overrides: Vec<String> = Vec::new();
                    for (programme_id, programme_name) in &programme_choices_for_rows {
                        if let Some(value) = modes_for_table.get(&scope_key(&cap_id, programme_id)) {
                            let pmode = value.get("mode").and_then(Value::as_str).unwrap_or("unknown");
                            let pceiling = value.get("ceiling").and_then(Value::as_str).unwrap_or("—");
                            overrides.push(format!("{programme_name}: {pmode} (ceiling {pceiling})"));
                        }
                    }
                    let overrides_text = if overrides.is_empty() { "—".to_owned() } else { overrides.join("; ") };
                    let updated = as_timestamp(&capability, "updated_at")
                        .map(|at| age(Some(at)))
                        .unwrap_or_else(|| "—".to_owned());
                    let dial = DIAL_MODES.iter().map(|(state, label)| {
                        let active = *state == mode_text.as_str();
                        let class = format!("pill {}", if active { mode_tone(state) } else { "muted" });
                        view! {
                            <span class=class data-mode=*state title=*label>{*label}</span>
                        }
                    }).collect_view();
                    let ceiling_buttons: AnyView = if can_set && mode_text != "prohibited" {
                        let capability_id = cap_id.clone();
                        let programme_id = selected.clone();
                        SETTABLE_CEILINGS.iter().map(|(value, label)| {
                            let capability_id = capability_id.clone();
                            let programme_id = programme_id.clone();
                            let ceiling_value = (*value).to_owned();
                            let active = ceiling.as_str() == *value;
                            view! {
                                <button
                                    class=if active { "btn small primary" } else { "btn small" }
                                    data-testid=format!("set-{code}-{value}")
                                    disabled=active
                                    on:click=move |_| {
                                        set_ceiling.run((
                                            capability_id.clone(),
                                            programme_id.clone(),
                                            ceiling_value.clone(),
                                        ));
                                    }
                                >{label.to_string()}</button>
                            }
                        }).collect_view().into_any()
                    } else {
                        view! {
                            <span class="muted">"Explicit deny — not settable on the dial."</span>
                        }.into_any()
                    };
                    view! {
                        <tr data-testid=format!("capability-{code}")>
                            <td>{domain_label}</td>
                            <td>
                                <div>{text(&capability, "label")}</div>
                                <div class="mono muted">{code.clone()}</div>
                            </td>
                            <td class="mono">{covered}</td>
                            <td>
                                <div class="dial" data-testid=format!("dial-{code}")>{dial}</div>
                                <div class="muted">
                                    {format!("mode {mode_text} · ceiling {ceiling} · decided by {decided_by}")}
                                </div>
                                <div class="muted">{format!("Programme scopes: {overrides_text}")}</div>
                            </td>
                            <td>{updated}</td>
                            <td>
                                <div class="approval-actions" data-testid=format!("set-controls-{code}")>
                                    {ceiling_buttons}
                                </div>
                            </td>
                        </tr>
                    }
                }).collect_view();
                view! {
                    <div style="overflow-x:auto">
                        <table class="table" data-testid="modes-capabilities-table">
                            <thead>
                                <tr>
                                    <th>"Domain"</th>
                                    <th>"Capability"</th>
                                    <th>"Covered actions"</th>
                                    <th>"Dial"</th>
                                    <th>"Last change"</th>
                                    <th>"Set ceiling"</th>
                                </tr>
                            </thead>
                            <tbody>{rows_view}</tbody>
                        </table>
                    </div>
                }.into_any()
            }}
        </section>

        <section class="panel" data-testid="modes-last-changes">
            <div class="ph"><span>"Last dial changes"</span><span class="muted">"audit.list"</span></div>
            {if !audit_read {
                view! { <Empty message="audit.list is not in this role's manifest.".to_owned()/> }.into_any()
            } else if last_changes.is_empty() {
                view! { <Empty message="No authority change has been recorded in this tenant yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table">
                        <thead><tr><th>"When"</th><th>"Action"</th><th>"Actor"</th><th>"Status"</th></tr></thead>
                        <tbody>
                            {last_changes.into_iter().map(|row| {
                                let when = as_timestamp(&row, "created_at").map(|at| age(Some(at))).unwrap_or_else(|| "—".to_owned());
                                let actor = short_id(row.get("actor_id").and_then(Value::as_str));
                                view! {
                                    <tr>
                                        <td>{when}</td>
                                        <td class="mono">{text(&row, "action")}</td>
                                        <td class="mono">{actor}</td>
                                        <td><StatusPill status=text(&row, "status")/></td>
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
