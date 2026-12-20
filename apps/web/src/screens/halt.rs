//! Halt — one control over the tenant's halt row, with its own audit history (#2377 U2).
//!
//! The write is `authority.halt_set`, through the console's one destructive gate path. The
//! history is the tenant's `tenant_halt:<tenant-id>` outbox events (`events.list`, newest
//! first — `authority.halted` / `authority.released` with the reason and actor) beside the
//! `authority.halt_set` rows `audit.list` records. While halted, `authority.autonomy` collapses
//! every Automatic capability to Approval; a read stays open so this screen remains usable.

use chrono::{DateTime, Utc};
use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::approvals::{Destructive, run_destructive};
use crate::components::{Empty, ErrorPanel, StatusPill, age, short_id};
use crate::evidence::{EvidenceDialog, GateEvidence};
use crate::screens::v2_data::{read_all_rows, read_rows, text};
use crate::state::AppCtx;

#[derive(Clone, Debug, Default)]
struct HaltData {
    /// `Some(true)` halted, `Some(false)` open, `None` when `events.list` could not tell.
    halted: Option<bool>,
    events_read: bool,
    audit_read: bool,
    history: Vec<Value>,
    invocations: Vec<Value>,
}

fn as_timestamp(row: &Value, key: &str) -> Option<DateTime<Utc>> {
    row.get(key)
        .cloned()
        .and_then(|value| serde_json::from_value::<DateTime<Utc>>(value).ok())
}

fn payload_text(row: &Value, key: &str) -> String {
    row.get("payload")
        .and_then(|payload| payload.get(key))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| "—".to_owned())
}

async fn load(ctx: AppCtx) -> Result<HaltData, ApiError> {
    let client = ctx.client();
    let mut data = HaltData::default();
    let tenant_id = ctx
        .active_tenant()
        .map(|tenant| tenant.tenant_id)
        .unwrap_or_default();

    if ctx.has_action("events.list") && !tenant_id.is_empty() {
        let topic = format!("tenant_halt:{tenant_id}");
        if let Ok(history) = read_all_rows(
            &client,
            "events.list",
            json!({ "topics": [topic], "limit": 100 }),
        )
        .await
        {
            data.events_read = true;
            data.history = history;
            data.halted = Some(false);
            if let Some(latest) = data.history.first() {
                data.halted = latest
                    .get("type")
                    .and_then(Value::as_str)
                    .map(|kind| kind == "authority.halted");
            }
        }
    }

    if ctx.has_action("audit.list") {
        // One recent page, never the whole append-only audit log: this panel is the recent
        // halt invocations, and the Audit screen is the full paged history.
        if let Ok(rows) = read_rows(&client, "audit.list", json!({ "limit": 100 })).await {
            data.audit_read = true;
            data.invocations = rows
                .into_iter()
                .filter(|row| text(row, "action") == "authority.halt_set")
                .collect();
        }
    }
    Ok(data)
}

#[component]
pub fn HaltScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let retry = Callback::new(move |_| data.refetch());
    let notice = RwSignal::new(Option::<String>::None);
    let reason = RwSignal::new(String::new());
    // The destructive control arms the evidence dialog with the validated halt input; only the
    // dialog's confirm runs the gate request, carrying the operator's evidence or waiver.
    let pending = RwSignal::new(Option::<(bool, String)>::None);

    let toggle = Callback::new(move |halted: bool| {
        let typed = reason.get_untracked().trim().to_owned();
        if halted && typed.is_empty() {
            notice.set(Some("A halt needs a reason.".to_owned()));
            return;
        }
        let reason_text = if typed.is_empty() {
            "released from the autonomy console".to_owned()
        } else {
            typed
        };
        pending.set(Some((halted, reason_text)));
    });

    view! {
        <section class="screen" aria-labelledby="halt-title">
            <header class="screen-head">
                <div>
                    <h1 id="halt-title">"Halt"</h1>
                    <p class="muted">
                        "One tenant-wide control. Halting collapses every Automatic capability to Approval; release restores the stored ceiling."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || notice.get().map(|message| view! {
                <p class="notice" role="status">{message}</p>
            })}
            {move || match data.get() {
                None => view! { <p class="muted">"Loading the tenant halt state…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => view! {
                    <HaltBody data=data reason=reason toggle=toggle can_halt=ctx.has_action("authority.halt_set") && ctx.has_action("approvals.request")/>
                }.into_any(),
            }}
            {move || pending.get().map(|(halted, reason_text)| {
                let ctx_now = ctx;
                let confirm_reason = reason_text.clone();
                view! {
                    <EvidenceDialog
                        title=if halted { "Halt the tenant".to_owned() } else { "Release the halt".to_owned() }
                        action="authority.halt_set".to_owned()
                        on_confirm=Callback::new(move |evidence: GateEvidence| {
                            let ctx = ctx_now;
                            pending.set(None);
                            let reason_text = confirm_reason.clone();
                            run_destructive(
                                ctx,
                                "authority.halt_set",
                                json!({ "halted": halted, "reason": reason_text }),
                                evidence,
                                InvokeOptions::default(),
                                move |outcome: Destructive| {
                                    match outcome {
                                        Destructive::Done => {
                                            notice.set(Some(if halted {
                                                "Tenant halted.".to_owned()
                                            } else {
                                                "Halt released.".to_owned()
                                            }));
                                            reason.set(String::new());
                                        }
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
fn HaltBody(
    data: HaltData,
    reason: RwSignal<String>,
    toggle: Callback<bool>,
    can_halt: bool,
) -> impl IntoView {
    let events_read = data.events_read;
    let audit_read = data.audit_read;
    let halted = data.halted;
    let history = data.history;
    let invocations = data.invocations;
    let halted_label = match halted {
        Some(true) => "halted",
        Some(false) => "open",
        None => "unknown",
    };
    let action_halted = halted != Some(true);
    let action_label = if halted == Some(true) {
        "Release halt"
    } else {
        "Halt tenant"
    };
    view! {
        <section class="panel" data-testid="halt-control">
            <div class="ph">
                <span>"Tenant halt"</span>
                <StatusPill status=halted_label.to_owned()/>
            </div>
            <p class="muted" data-testid="halt-state">
                {if !events_read {
                    "Halt state is unknown: events.list is not in this role's manifest.".to_owned()
                } else if halted == Some(true) {
                    "The tenant is halted. Every Automatic capability resolves to Approval and every effect above read is refused with 409 tenant_halted, except authority.halt_set.".to_owned()
                } else {
                    "The tenant is open: no tenant_halt row exists.".to_owned()
                }}
            </p>
            {if can_halt {
                view! {
                    <div class="filterbar">
                        <label class="filter">
                            <span>"Reason"</span>
                            <input
                                type="text"
                                aria-label="Halt reason"
                                placeholder="Why halt or release the tenant"
                                prop:value=move || reason.get()
                                on:input=move |event| reason.set(event_target_value(&event))
                            />
                        </label>
                        <button
                            class=if action_halted { "btn danger" } else { "btn primary" }
                            data-testid="halt-toggle"
                            on:click=move |_| toggle.run(action_halted)
                        >
                            {action_label}
                        </button>
                    </div>
                }.into_any()
            } else {
                view! {
                    <Empty message="authority.halt_set is not in this role's manifest; the halt control is read-only here.".to_owned()/>
                }.into_any()
            }}
        </section>

        <section class="panel" data-testid="halt-history">
            <div class="ph">
                <span>"Halt history"</span>
                <span class="muted">"tenant_halt outbox events"</span>
            </div>
            {if !events_read {
                view! { <Empty message="events.list is not in this role's manifest; no halt event history is shown.".to_owned()/> }.into_any()
            } else if history.is_empty() {
                view! { <Empty message="This tenant has never been halted.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table" data-testid="halt-events-table">
                        <thead>
                            <tr><th>"When"</th><th>"Event"</th><th>"Reason"</th><th>"Actor"</th></tr>
                        </thead>
                        <tbody>
                            {history.into_iter().map(|row| {
                                let when = as_timestamp(&row, "created_at")
                                    .map(|at| age(Some(at)))
                                    .unwrap_or_else(|| "—".to_owned());
                                let actor = payload_text(&row, "actor_id");
                                view! {
                                    <tr>
                                        <td>{when}</td>
                                        <td><StatusPill status=text(&row, "type")/></td>
                                        <td>{payload_text(&row, "reason")}</td>
                                        <td class="mono">{short_id(Some(&actor))}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any()
            }}
        </section>

        <section class="panel" data-testid="halt-audit">
            <div class="ph">
                <span>"Halt audit rows"</span>
                <span class="muted">"authority.halt_set · latest 100 audit events"</span>
            </div>
            {if !audit_read {
                view! { <Empty message="audit.list is not in this role's manifest.".to_owned()/> }.into_any()
            } else if invocations.is_empty() {
                view! { <Empty message="No authority.halt_set invocation appears in the latest 100 audit events.".to_owned()/> }.into_any()
            } else {
                view! {
                    <table class="table" data-testid="halt-audit-table">
                        <thead><tr><th>"When"</th><th>"Actor"</th><th>"Status"</th><th>"Invocation"</th></tr></thead>
                        <tbody>
                            {invocations.into_iter().map(|row| {
                                let when = as_timestamp(&row, "created_at")
                                    .map(|at| age(Some(at)))
                                    .unwrap_or_else(|| "—".to_owned());
                                let actor = short_id(row.get("actor_id").and_then(Value::as_str));
                                let id = short_id(row.get("id").and_then(Value::as_str));
                                view! {
                                    <tr>
                                        <td>{when}</td>
                                        <td class="mono">{actor}</td>
                                        <td><StatusPill status=text(&row, "status")/></td>
                                        <td class="mono">{id}</td>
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
