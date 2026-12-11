//! Reviews — the `/studio` pane for the tenant's needs-review inbox (conveyor#1821).
//!
//! `review.inbox` lists the tenant's open review items; each item names the run it references,
//! the requester and the time it was queued, from which the pane derives the age. `review.dismiss`
//! takes `{ item_id, reason }` and moves the item out of the open queue with a recorded actor,
//! time and reason. The reason is required: an empty one is refused here, before the call, so the
//! server never records a silent dismissal. A server refusal is shown verbatim, never replaced by
//! a guess, and an empty queue is a named empty state — never a fixture row.

use leptos::prelude::*;
use leptos_router::components::A;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Planned, age};
use crate::state::AppCtx;

/// One open review item, as `review.inbox` returns it. The field names are the store's own
/// `review_item` columns (crates/store/src/review.rs): `id` is what `review.dismiss` takes as
/// `item_id`, `run_id` is the run identity, `requested_by` is the principal that asked for the
/// review, and `created_at` is the RFC 3339 instant the run was queued — its distance from now is
/// the item's age.
#[derive(Clone, Debug, Default, Deserialize)]
struct ReviewItem {
    #[serde(default)]
    id: String,
    #[serde(default)]
    run_id: String,
    #[serde(default)]
    requested_by: String,
    #[serde(default)]
    created_at: Option<String>,
}

impl ReviewItem {
    /// `just now` / `12 min` / `3 h` / `2 d` — the same age the approvals screens show.
    fn age_label(&self) -> String {
        age(self
            .created_at
            .as_deref()
            .and_then(|at| at.parse::<chrono::DateTime<chrono::Utc>>().ok()))
    }
}

/// `review.inbox` answers `{ "items": [...] }` (the `Page` envelope every `*.list` uses); a bare
/// array is accepted too, so a leaner handler does not make the pane blank.
fn items_from_output(output: Value) -> Result<Vec<ReviewItem>, ApiError> {
    let items = if output.is_array() {
        output
    } else {
        output
            .get("items")
            .cloned()
            .unwrap_or(Value::Array(Vec::new()))
    };
    serde_json::from_value(items)
        .map_err(|error| ApiError::Network(format!("review inbox: {error}")))
}

fn or_dash(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        "—".to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[component]
pub fn ReviewsPane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let notice = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);

    let queue = LocalResource::new(move || {
        // Every reactive input is read before the first await.
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let granted = ctx.has_action("review.inbox");
        async move {
            if !granted {
                return Ok(Vec::<ReviewItem>::new());
            }
            let invocation = client
                .invoke("review.inbox", json!({}), InvokeOptions::default())
                .await?;
            items_from_output(invocation.output)
        }
    });
    let retry = Callback::new(move |_| queue.refetch());

    view! {
        <section class="screen" aria-labelledby="studio-reviews-title">
            <header class="screen-head">
                <div>
                    <h1 id="studio-reviews-title">"Reviews"</h1>
                    <p class="muted">
                        "The tenant's open review queue. Dismissing an item with a reason removes it from this list; the record keeps the actor, the time and the reason."
                    </p>
                </div>
            </header>
            {move || {
                if !ctx.has_action("review.inbox") {
                    return view! {
                        <Planned
                            title="Reviews is planned".to_owned()
                            detail="review.inbox is not in this role's manifest; this pane appears when the review inbox action is granted.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <section class="panel" data-testid="studio-reviews">
                        <div class="panel-head">
                            <div>
                                <h2>"Open review items"</h2>
                                <p class="muted">
                                    "A dismissal needs a reason; the reason is recorded with the actor and the time, not discarded."
                                </p>
                            </div>
                            <button
                                class="btn small"
                                data-testid="studio-reviews-refresh"
                                on:click=move |_| queue.refetch()
                            >
                                "Refresh"
                            </button>
                        </div>
                        {move || notice.get().map(|message| view! {
                            <p class="notice" role="alert" data-testid="studio-reviews-notice">{message}</p>
                        })}
                        {move || match queue.get() {
                            None => view! {
                                <p class="muted">"Reading the review queue…"</p>
                            }.into_any(),
                            Some(Err(error)) => view! {
                                <ErrorPanel error=error on_retry=retry/>
                            }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <div data-testid="studio-reviews-empty">
                                    <Empty message="No review item is open in this tenant. review.request puts a run in the queue; this list stays empty until then.".to_owned()/>
                                </div>
                            }.into_any(),
                            Some(Ok(rows)) => view! {
                                <table class="table" data-testid="studio-reviews-queue">
                                    <thead>
                                        <tr>
                                            <th>"Run"</th>
                                            <th>"Requester"</th>
                                            <th>"Age"</th>
                                            <th>"Dismiss"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows.into_iter().map(|item| {
                                            let reason = RwSignal::new(String::new());
                                            let item_id = item.id.clone();
                                            let run_label = or_dash(&item.run_id);
                                            let requester = or_dash(&item.requested_by);
                                            let age_label = item.age_label();
                                            let can_dismiss =
                                                !item.id.trim().is_empty() && ctx.has_action("review.dismiss");
                                            let on_dismiss = move |_event: web_sys::MouseEvent| {
                                                if busy.get_untracked() {
                                                    return;
                                                }
                                                let reason_text = reason.get_untracked();
                                                let reason_text = reason_text.trim().to_owned();
                                                if reason_text.is_empty() {
                                                    notice.set(Some(
                                                        "A reason is required to dismiss a review item.".to_owned(),
                                                    ));
                                                    return;
                                                }
                                                let id = item_id.clone();
                                                busy.set(true);
                                                notice.set(None);
                                                leptos::task::spawn_local(async move {
                                                    match ctx
                                                        .invoke(
                                                            "review.dismiss",
                                                            json!({ "item_id": id, "reason": reason_text }),
                                                            InvokeOptions::default(),
                                                        )
                                                        .await
                                                    {
                                                        Ok(_) => {
                                                            notice.set(Some(
                                                                "Dismissed. The item left the open queue.".to_owned(),
                                                            ));
                                                            refresh.update(|count| *count += 1);
                                                        }
                                                        Err(error) => notice.set(Some(error.to_string())),
                                                    }
                                                    busy.set(false);
                                                });
                                            };
                                            view! {
                                                <tr data-testid="studio-review-item" data-id=item.id.clone()>
                                                    <td class="mono">
                                                        {if item.run_id.trim().is_empty() {
                                                            view! { <span>{run_label}</span> }.into_any()
                                                        } else {
                                                            view! {
                                                                <A href=format!("/runs/{}", item.run_id)>
                                                                    <span data-testid="studio-review-run-link">
                                                                        {run_label}
                                                                    </span>
                                                                </A>
                                                            }
                                                            .into_any()
                                                        }}
                                                    </td>
                                                    <td>{requester}</td>
                                                    <td>{age_label}</td>
                                                    <td>
                                                        {if can_dismiss {
                                                            view! {
                                                                <div class="toolbar">
                                                                    <input
                                                                        type="text"
                                                                        aria-label="Dismissal reason"
                                                                        placeholder="Why is this item dismissed?"
                                                                        data-testid="studio-review-reason"
                                                                        prop:value=move || reason.get()
                                                                        on:input=move |event| reason.set(event_target_value(&event))
                                                                    />
                                                                    <button
                                                                        class="btn small"
                                                                        data-testid="studio-review-dismiss"
                                                                        disabled=move || busy.get()
                                                                        on:click=on_dismiss
                                                                    >
                                                                        "Dismiss"
                                                                    </button>
                                                                </div>
                                                            }.into_any()
                                                        } else {
                                                            view! {
                                                                <span class="muted">
                                                                    "review.dismiss is not in this role's manifest"
                                                                </span>
                                                            }.into_any()
                                                        }}
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any(),
                        }}
                    </section>
                }
                .into_any()
            }}
        </section>
    }
}
