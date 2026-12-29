//! Today — the work queue. It answers one question: what needs a person next?
//!
//! It composes existing reads only: `approvals.list` (pending), `runs.list` (failed/running),
//! `documents.list` (publish requested) and `review.inbox` (the needs-review queue). There is no
//! `andon.get`, no `cards.list` and no expiry sweep: those are contract gaps recorded in the
//! plan, not things this screen invents.
//!
//! It is also the reference page of the studio design-system migration: the root carries
//! `data-ds="studio"` and the page uses the pack's `.page` / `.page-head` / `.metrics` / `.panel`
//! idiom. Every number and row still comes from the reads above.

use leptos::prelude::*;
use leptos_router::components::A;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, StatusPill, age, error_text};
use crate::models::{ApprovalOut, RunOut};
use crate::screens::platform::Platform;
use crate::screens::v2_data::{read_all_items, read_all_rows};
use crate::screens::walk_reads::WalkReads;
use crate::sse;
use crate::state::AppCtx;

#[derive(Clone, Debug)]
struct TodayData {
    approvals: Vec<ApprovalOut>,
    runs: Vec<RunOut>,
    /// `documents.list { publish_requested: true }` — drafts their author asked to publish.
    /// A failed read is kept as an error so the section names it instead of rendering empty.
    requests: Result<Vec<Value>, ApiError>,
    /// `review.inbox` — runs a reviewer queued for review.
    reviews: Result<Vec<Value>, ApiError>,
}

fn action_items(value: &Value) -> Vec<Value> {
    value
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn load(ctx: AppCtx) -> LocalResource<Result<TodayData, ApiError>> {
    LocalResource::new(move || async move {
        // Read the tenant so a switch refetches this projection.
        let _tenant = ctx.tenant.get();
        let client = ctx.client();

        let approvals: Vec<ApprovalOut> = read_all_items(
            &client,
            "approvals.list",
            json!({ "status": "pending", "limit": 50 }),
        )
        .await?;

        let failed: Vec<RunOut> = read_all_items(
            &client,
            "runs.list",
            json!({ "status": "failed", "limit": 25 }),
        )
        .await?;

        let running: Vec<RunOut> = read_all_items(
            &client,
            "runs.list",
            json!({ "status": "running", "limit": 25 }),
        )
        .await?;

        // The two review sources: an action absent from the manifest is simply not read, so
        // the panel names itself empty rather than claiming "nothing is waiting".
        let requests = if ctx.has_action("documents.list") {
            read_all_rows(
                &client,
                "documents.list",
                json!({ "publish_requested": true, "limit": 50 }),
            )
            .await
        } else {
            Ok(Vec::new())
        };
        let reviews = if ctx.has_action("review.inbox") {
            client
                .invoke("review.inbox", json!({}), InvokeOptions::default())
                .await
                .map(|invocation| action_items(&invocation.output))
        } else {
            Ok(Vec::new())
        };

        let mut runs = failed;
        runs.extend(running);
        Ok(TodayData {
            approvals,
            runs,
            requests,
            reviews,
        })
    })
}

/// `/` renders Today for a member; a workspace-less platform admin has no tenant to read.
#[component]
pub fn Today() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let no_workspace = ctx.me.get().is_some_and(|me| me.memberships.is_empty());
    if no_workspace {
        view! { <Platform/> }.into_any()
    } else {
        view! { <TodayScreen/> }.into_any()
    }
}

/// The member's Today page; `TodayBody` below is its loaded-data view.
#[component]
fn TodayScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = load(ctx);
    let subscription = RwSignal::new(None::<sse::Subscription>);

    Effect::new(move |_| {
        let tenant = ctx.tenant.get();
        subscription.update(|slot| {
            if let Some(old) = slot.take() {
                old.abort();
            }
        });
        // Sign-out clears the tenant before navigation; do not open a credential-less stream
        // whose 401 would start a recovery away from the sign-out redirect.
        if tenant.is_none() {
            return;
        }
        let target = data;
        match sse::subscribe(
            ctx.client(),
            "run,approval,document".to_owned(),
            None,
            move |frame| match frame {
                Ok(frame)
                    if frame.event == "resync"
                        || frame.event.starts_with("run.")
                        || frame.event.starts_with("approval.")
                        || frame.event.starts_with("document.") =>
                {
                    target.refetch();
                }
                _ => {}
            },
        ) {
            Ok(sub) => subscription.set(Some(sub)),
            Err(error) => ctx.report(&error),
        }
    });

    on_cleanup(move || {
        subscription.update(|slot| {
            if let Some(old) = slot.take() {
                old.abort();
            }
        });
    });

    let retry = Callback::new(move |_| data.refetch());
    let greeting = move || {
        let name = ctx
            .me
            .get()
            .map(|me| me.principal.display_name)
            .unwrap_or_else(|| "there".to_owned());
        greeting_for(&name)
    };
    let eyebrow = move || match ctx.active_tenant() {
        Some(tenant) => format!(
            "Tenant workspace · tenant {} · role {}",
            tenant.tenant_id,
            crate::app::role_label(&tenant.role)
        ),
        None => "Tenant workspace · tenant —".to_owned(),
    };

    view! {
        <div class="page" data-ds="studio" aria-labelledby="today-title">
            <div class="page-head">
                <div>
                    <span class="eyebrow">{eyebrow}</span>
                    <h1 id="today-title">"Today"</h1>
                    <p>{greeting}</p>
                </div>
                <div class="row">
                    <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
                </div>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => view! { <TodayBody data=data retry=retry/> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn TodayBody(data: TodayData, retry: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    // The tenant line is Advanced-only, as it was before the studio port: `.adv` is hidden
    // unless the root carries `data-adv="on"`.
    let tenant_line = move || match ctx.active_tenant() {
        Some(tenant) => format!(
            "tenant {} · role {}",
            tenant.tenant_id,
            crate::app::role_label(&tenant.role)
        ),
        None => "tenant —".to_owned(),
    };
    let approvals = data.approvals;
    let runs = data.runs;
    let requests = data.requests;
    let reviews = data.reviews;
    let approvals_count = approvals.len();
    let runs_count = runs.len();
    let requests_count = match &requests {
        Ok(items) => items.len().to_string(),
        Err(_) => "—".to_owned(),
    };
    let reviews_count = match &reviews {
        Ok(items) => items.len().to_string(),
        Err(_) => "—".to_owned(),
    };
    let stopped_count = runs.iter().filter(|run| run.status == "failed").count();

    view! {
        <p class="adv blk mono">{tenant_line}</p>
        <div class="metrics">
            <div class="metric">
                <div class="label"><i class="dot orange"></i>"Decisions waiting"</div>
                <div class="metric-number">{approvals_count}</div>
                <small>"Pending human gates in this tenant"</small>
            </div>
            <div class="metric">
                <div class="label"><i class="dot green"></i>"Awaiting publication"</div>
                <div class="metric-number">{requests_count.clone()}</div>
                <small>"Drafts their author asked to publish"</small>
            </div>
            <div class="metric">
                <div class="label"><i class="dot orange"></i>"Needs review"</div>
                <div class="metric-number">{reviews_count.clone()}</div>
                <small>"Runs a reviewer queued"</small>
            </div>
            <div class="metric">
                <div class="label"><i class="dot red"></i>"Runs stopped"</div>
                <div class="metric-number">{stopped_count}</div>
                <small>"Failed runs that need a look"</small>
            </div>
        </div>

        <div class="grid-2">
            <section class="panel" aria-labelledby="approvals-title">
                <div class="panel-head">
                    <h2 id="approvals-title">"Waiting on you"</h2>
                    <span class="badge orange">{approvals_count}</span>
                </div>
                <div class="panel-body">
                    {if approvals.is_empty() {
                        view! { <Empty message="No pending decisions.".to_owned()/> }.into_any()
                    } else {
                        view! {
                            <div class="rows">
                                {approvals.into_iter().map(|approval| view! {
                                    <article class="row-card">
                                        <div class="row-main">
                                            <div class="row-title">{approval.gate}</div>
                                            <div class="row-sub">
                                                {approval.card_id.clone().map(|id| view! {
                                                    <A href=format!("/card/{id}")>{short(&id)}</A>
                                                })}
                                                {approval.run_id.clone().map(|id| view! {
                                                    <span class="mono">{short(&id)}</span>
                                                })}
                                                <span class="muted">{approval.kind}</span>
                                            </div>
                                        </div>
                                        <div class="row-side">
                                            <span class="mono muted">{age(approval.created_at)}</span>
                                            <StatusPill status=approval.status/>
                                        </div>
                                    </article>
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }}
                </div>
            </section>

            <section class="panel" aria-labelledby="publication-title">
                <div class="panel-head">
                    <h2 id="publication-title">"Awaiting publication"</h2>
                    <span class="badge green">{requests_count.clone()}</span>
                </div>
                <div class="panel-body">
                    {match requests {
                        Err(error) => view! {
                            <div class="callout warn" role="alert" data-testid="today-requests-error">
                                <p>{error_text(&error)}</p>
                                <button class="btn small" on:click=move |_| retry.run(())>"Try again"</button>
                            </div>
                        }.into_any(),
                        Ok(requests) if requests.is_empty() => {
                            view! { <Empty message="No draft is waiting for publication.".to_owned()/> }.into_any()
                        }
                        Ok(requests) => view! {
                            <div class="rows">
                                {requests.into_iter().map(|request| {
                                    let id = text(&request, "id");
                                    let title = text(&request, "title");
                                    let author = text(&request, "updated_by_name");
                                    let requested = text(&request, "publish_requested_at");
                                    view! {
                                        <article class="row-card">
                                            <div class="row-main">
                                                <div class="row-title">{title}</div>
                                                <div class="row-sub">
                                                    <span class="muted">{author}</span>
                                                    <span class="mono muted">{requested}</span>
                                                </div>
                                            </div>
                                            <div class="row-side">
                                                <A href=format!("/outputs?view=review&doc={id}")>"Review"</A>
                                            </div>
                                        </article>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any(),
                    }}
                </div>
            </section>

            <section class="panel" aria-labelledby="review-title">
                <div class="panel-head">
                    <h2 id="review-title">"Needs review"</h2>
                    <span class="badge orange">{reviews_count.clone()}</span>
                </div>
                <div class="panel-body">
                    {match reviews {
                        Err(error) => view! {
                            <div class="callout warn" role="alert" data-testid="today-reviews-error">
                                <p>{error_text(&error)}</p>
                                <button class="btn small" on:click=move |_| retry.run(())>"Try again"</button>
                            </div>
                        }.into_any(),
                        Ok(reviews) if reviews.is_empty() => {
                            view! { <Empty message="No run is waiting for review.".to_owned()/> }.into_any()
                        }
                        Ok(reviews) => view! {
                            <div class="rows">
                                {reviews.into_iter().map(|item| {
                                    let run = text(&item, "run_id");
                                    let requested_by = text(&item, "requested_by");
                                    let created = text(&item, "created_at");
                                    view! {
                                        <article class="row-card">
                                            <div class="row-main">
                                                <div class="row-title">
                                                    <A href=format!("/runs/{run}")>{short(&run)}</A>
                                                </div>
                                                <div class="row-sub">
                                                    <span class="muted">{requested_by}</span>
                                                    <span class="mono muted">{created}</span>
                                                </div>
                                            </div>
                                        </article>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any(),
                    }}
                </div>
            </section>

            <section class="panel" aria-labelledby="runs-title">
                <div class="panel-head">
                    <h2 id="runs-title">"Runs that stopped or are in flight"</h2>
                    <span class="badge green">{runs_count}</span>
                </div>
                <div class="panel-body">
                    {if runs.is_empty() {
                        view! { <Empty message="Nothing is stuck.".to_owned()/> }.into_any()
                    } else {
                        view! {
                            <div class="rows">
                                {runs.into_iter().map(|run| {
                                    let card = run.card_id.clone();
                                    view! {
                                        <article class="row-card">
                                            <div class="row-main">
                                                <div class="row-title">
                                                    {match card.clone() {
                                                        Some(id) => view! { <A href=format!("/card/{id}")>{short(&id)}</A> }.into_any(),
                                                        None => view! { <span class="mono">{short(&run.id)}</span> }.into_any(),
                                                    }}
                                                </div>
                                                <div class="row-sub">
                                                    <span class="muted">{run.error_class.clone().unwrap_or_default()}</span>
                                                    {run.started_at.map(|at| view! {
                                                        <span class="muted">"started " {age(Some(at))} " ago"</span>
                                                    })}
                                                </div>
                                            </div>
                                            <div class="row-side">
                                                <StatusPill status=run.status/>
                                            </div>
                                        </article>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }}
                </div>
            </section>
            <WalkReads title="Today".to_owned() actions=vec!["portfolios.list", "programmes.list"]/>
        </div>
    }
}

fn greeting_for(name: &str) -> String {
    let hour = js_sys::Date::new_0().get_hours();
    let part = if hour < 12 {
        "morning"
    } else if hour < 18 {
        "afternoon"
    } else {
        "evening"
    };
    format!("Good {part}, {name}")
}

fn short(id: &str) -> String {
    id.chars().take(8).collect()
}
