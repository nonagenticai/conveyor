//! Approvals — the list that reads a gate with no board, card, run or eval.
//!
//! Every destructive action asks for one of these before it runs (SPEC_V2 §11.4, #282), and the
//! console's destructive flow creates them (#285). Most of the actions it gates belong to no
//! parent object — `documents.delete`, `secrets.delete`, `models.delete` — so this screen, not a
//! card's cockpit, is where their gate is read and decided.
//!
//! A row shows what an approver needs to judge it: the action, the **target** it authorises, the
//! typed evidence the gate resolved, the proposed input, who asked, and how long it has waited.
//! The decide control is present for every
//! gate the caller may decide; where the tenant forbids self-approval and the caller is the
//! requester, it is **disabled with the reason** rather than hidden — a screen that silently
//! omits the control reads as "nothing to do here", which is wrong.

use std::collections::BTreeMap;

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Planned, age, short_id};
use crate::models::ApprovalOut;
use crate::screens::type_question::{AnswerTold, QuestionCard, Told};
use crate::screens::v2_data::{read_all_items, read_all_rows};
use crate::screens::walk_reads::WalkReads;
use crate::state::AppCtx;

#[derive(Clone, Debug)]
struct ApprovalsData {
    rows: Vec<ApprovalOut>,
    /// The tenant's policy per action: `(approval, self_approval)`.
    policies: BTreeMap<String, (String, String)>,
    /// The caller's own principal id, so a self-gate is recognisable.
    me: String,
    /// Whether the caller may record the sole-holder waiver (D77) on a gate's policy.
    can_write_policies: bool,
    /// Published decision documents a delegated decision can act under (#2181 P2).
    decision_docs: Vec<Value>,
}

fn load(ctx: AppCtx) -> LocalResource<Result<ApprovalsData, ApiError>> {
    LocalResource::new(move || async move {
        // Re-read on a tenant switch like every other screen.
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        let approvals: Vec<ApprovalOut> = read_all_items::<ApprovalOut>(
            &client,
            "approvals.list",
            json!({"status": "pending", "limit": 100}),
        )
        .await?;
        // One policy read per distinct action, not per row. An action with no policy row
        // answers the strict default; a refused read is the same default, never a waiver.
        let mut policies = BTreeMap::new();
        for row in &approvals {
            if policies.contains_key(&row.gate) {
                continue;
            }
            let pair = crate::approvals::policy_for(&client, &row.gate).await;
            policies.insert(row.gate.clone(), pair);
        }
        let me = ctx.me.get().map(|me| me.principal.id).unwrap_or_default();
        let mut decision_docs = Vec::new();
        if ctx.has_action("documents.list")
            && ctx.has_action("approvals.decide")
            && let Ok(documents) = read_all_rows(
                &client,
                "documents.list",
                json!({"category": "decision", "limit": 100}),
            )
            .await
        {
            decision_docs = documents
                .into_iter()
                .filter(|document| {
                    document.get("status").and_then(Value::as_str) == Some("active")
                        && document
                            .get("published_at")
                            .and_then(Value::as_str)
                            .is_some()
                })
                .collect();
        }
        Ok(ApprovalsData {
            rows: approvals,
            policies,
            me,
            can_write_policies: ctx.has_action("approval_policies.set"),
            decision_docs,
        })
    })
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

#[component]
pub fn Approvals() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = load(ctx);
    let retry = Callback::new(move |_| data.refetch());
    let notice = RwSignal::new(Option::<String>::None);
    let told = RwSignal::new(Option::<Told>::None);
    let on_told = Callback::new(move |text: Told| {
        told.set(Some(text));
        data.refetch();
    });

    // A requires-answer gate always sends its note, even when empty: the writer's 422 is then
    // surfaced on the screen instead of a decision being recorded without the answer. A normal
    // gate sends the note only when the person typed one.
    let decide = move |approval_id: String, decision: &'static str, answer: Option<String>| {
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            let mut input = json!({"approval_id": approval_id, "decision": decision});
            if let Some(answer) = answer {
                input["note"] = Value::String(answer);
            }
            match ctx
                .invoke("approvals.decide", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    notice.set(Some(match decision {
                        "approve" => "Approved.".to_owned(),
                        _ => "Rejected.".to_owned(),
                    }));
                    data.refetch();
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };

    let delegation_doc = RwSignal::new(String::new());
    let delegate = move |approval_id: String, delegation_ref: String| {
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            let input = json!({
                "approval_id": approval_id,
                "decision": "delegate",
                "delegation_ref": delegation_ref,
            });
            match ctx
                .invoke("approvals.decide", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    notice.set(Some(
                        "Delegated under the named decision document.".to_owned(),
                    ));
                    data.refetch();
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };

    // D77: a holder of `approvals:write` records the sole-holder waiver on a gate's policy here.
    // The server is the judge — a multi-human tenant, a destructive action or an ungoverned gate
    // is refused, and the notice shows the server's field error.
    let set_waiver = move |gate: String| {
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            let input = json!({
                "action": gate.clone(),
                "approval": "required",
                "self_approval": "allowed",
            });
            match ctx
                .invoke("approval_policies.set", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    notice.set(Some(format!("Sole-holder waiver recorded for {gate}.")));
                    data.refetch();
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };

    view! {
        <section class="screen">
            <header class="screen-head">
                <div>
                    <h1>"Approvals"</h1>
                    <p class="muted">
                        "Gates waiting for a person. A destructive action runs only after the gate \
                         naming its target is approved."
                    </p>
                </div>
            </header>

            {move || notice.get().map(|text| view! { <p class="notice">{text}</p> })}
            <AnswerTold told=told/>

            {move || {
                if !ctx.has_action("approvals.list") {
                    return view! {
                        <Planned
                            title="Approvals".to_owned()
                            detail="This role cannot list approvals, so no gate is shown here."
                                .to_owned()
                        />
                    }.into_any();
                }
                match data.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <ErrorPanel error=error on_retry=retry/>
                    }.into_any(),
                    Some(Ok(loaded)) if loaded.rows.is_empty() => view! {
                        <Empty message="No gate is waiting. A destructive action that needs \
                             approval appears here the moment it is asked for.".to_owned()/>
                    }.into_any(),
                    Some(Ok(loaded)) => {
                        let me = loaded.me.clone();
                        let policies = loaded.policies.clone();
                        let can_write_policies = loaded.can_write_policies;
                        let decision_docs = loaded.decision_docs.clone();
                        let has_decision_docs = !decision_docs.is_empty();
                        let rows = loaded.rows.iter().map(|row| {
                            let (.., self_approval) = policies
                                .get(&row.gate)
                                .cloned()
                                .unwrap_or_else(|| ("required".to_owned(), "forbidden".to_owned()));
                            let mine = !me.is_empty()
                                && row.requested_by.as_deref() == Some(me.as_str());
                            // The requester may not decide their own gate unless the tenant
                            // allows it; say why, do not hide the control.
                            let refusal =
                                crate::approvals::self_gate_refusal(mine, &self_approval);
                            if let Some(question) = row.question.clone() {
                                return view! {
                                    <QuestionCard
                                        row=row.clone()
                                        question=question
                                        self_approval=self_approval
                                        refusal=refusal
                                        on_told=on_told
                                    />
                                }
                                .into_any();
                            }
                            let waive_gate = row.gate.clone();
                            let can_waive = can_write_policies && self_approval != "allowed";
                            // A requires-answer question gets a box, and its note travels with
                            // the decision; the writer refuses an empty one with a 422 that the
                            // notice line shows. A normal gate keeps the bare approve/reject.
                            let requires_answer = row.requires_answer;
                            let answer = RwSignal::new(String::new());
                            let approve_id = row.id.clone();
                            let reject_id = row.id.clone();
                            view! {
                                <article class="panel approval-row" data-approval=row.id.clone()>
                                    <header class="approval-head">
                                        <span class="mono action">{row.gate.clone()}</span>
                                        <span class="muted">{age(row.created_at)}</span>
                                    </header>
                                    <p class="approval-target mono" data-target=row.target.clone().unwrap_or_default()>
                                        {row.target.clone().unwrap_or_else(|| "(no target)".to_owned())}
                                    </p>
                                    {(!row.evidence.is_empty()).then(|| {
                                        let items = row
                                            .evidence
                                            .iter()
                                            .map(|item| {
                                                let kind = item
                                                    .get("kind")
                                                    .and_then(Value::as_str)
                                                    .unwrap_or("evidence");
                                                let id = item
                                                    .get("id")
                                                    .and_then(Value::as_str)
                                                    .unwrap_or("—");
                                                format!("{kind} {id}")
                                            })
                                            .collect::<Vec<_>>()
                                            .join(", ");
                                        view! {
                                            <p class="muted evidence" data-testid="approval-evidence">
                                                {"Evidence: "}{items}
                                            </p>
                                        }
                                    })}
                                    <p class="muted">
                                        "Requested by "
                                        {row.requested_by_label.clone()
                                            .or_else(|| row.requested_by.as_ref().map(|id| short_id(Some(id))))
                                            .unwrap_or_else(|| "an unknown principal".to_owned())}
                                        {" · "}
                                        {row.approvals}
                                        " of "
                                        {row.required_decisions}
                                        " decisions"
                                    </p>
                                    <p class="muted" data-testid="policy-self-approval">
                                        {"Self-approval: "}{self_approval.clone()}
                                    </p>
                                    {row.description.clone().map(|text| view! { <p class="approval-text">{text}</p> })}
                                    {row.proposed_input.clone().map(|input| view! {
                                        <pre class="mono proposed">{pretty(&input)}</pre>
                                    })}
                                    {row.proposed_answer.clone().map(|text| view! {
                                        <p class="muted">{format!("Proposed: {text}")}</p>
                                    })}
                                    {requires_answer.then(|| view! {
                                        <label class="filter">
                                            <span>"Answer (required)"</span>
                                            <textarea
                                                rows="2"
                                                placeholder="An empty answer is refused"
                                                prop:value=move || answer.get()
                                                on:input=move |event| answer.set(event_target_value(&event))
                                            ></textarea>
                                        </label>
                                    })}
                                    <div class="approval-actions">
                                        <button
                                            class="btn small"
                                            disabled=refusal.is_some()
                                            title=refusal.unwrap_or_default()
                                            on:click=move |_| decide(
                                                approve_id.clone(),
                                                "approve",
                                                requires_answer.then(|| answer.get_untracked()),
                                            )
                                        >"Approve"</button>
                                        <button
                                            class="btn small ghost"
                                            disabled=refusal.is_some()
                                            title=refusal.unwrap_or_default()
                                            on:click=move |_| decide(
                                                reject_id.clone(),
                                                "reject",
                                                requires_answer.then(|| answer.get_untracked()),
                                            )
                                        >"Reject"</button>
                                        {has_decision_docs.then(|| {
                                            let delegate_id = row.id.clone();
                                            let refusal_title = refusal
                                                .unwrap_or("Delegate under the selected published decision document");
                                            view! {
                                                <button
                                                    class="btn small ghost"
                                                    data-testid="delegate-approval"
                                                    disabled=refusal.is_some()
                                                    title=refusal_title
                                                    on:click=move |_| {
                                                        let delegation_ref = delegation_doc.get_untracked();
                                                        if delegation_ref.is_empty() {
                                                            notice.set(Some("Choose a published decision document first.".to_owned()));
                                                        } else {
                                                            delegate(delegate_id.clone(), delegation_ref);
                                                        }
                                                    }
                                                >"Delegate"</button>
                                            }
                                        })}
                                        {refusal.map(|reason| view! {
                                            <span class="muted refusal">{reason}</span>
                                        })}
                                        {can_waive.then(|| view! {
                                            <button
                                                class="btn small ghost"
                                                data-testid="record-sole-holder-waiver"
                                                title="Record the sole-holder waiver for this gate (a tenant with one active human member only)"
                                                on:click=move |_| set_waiver(waive_gate.clone())
                                            >"Allow sole-holder self-approval"</button>
                                        })}
                                    </div>
                                </article>
                            }
                            .into_any()
                        }).collect_view();
                        view! {
                            {has_decision_docs.then(|| view! {
                                <div class="filterbar">
                                    <label class="filter">
                                        <span>"Published decision document (delegate)"</span>
                                        <select on:change=move |event| delegation_doc.set(event_target_value(&event))>
                                            <option value="">"Choose a decision document"</option>
                                            {decision_docs.into_iter().map(|document| {
                                                let id = document.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
                                                let title = document.get("title").and_then(Value::as_str).unwrap_or("decision").to_owned();
                                                let label = format!("{title} · {}", short_id(Some(&id)));
                                                view! { <option value=id.clone()>{label}</option> }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                </div>
                            })}
                            <div class="approvals">{rows}</div>
                        }.into_any()
                    }
                }
            }}
        <WalkReads title="Approvals".to_owned() actions=vec!["approval_policies.list"]/>
        </section>
    }
}
