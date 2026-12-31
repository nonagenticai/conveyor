//! The walk screens' extra reads on a console route (issue #2673).
//!
//! Two clients, one contract: where the Gemba Walk screen on a route reads an action the console
//! screen does not, the console renders the same read in a quiet supplementary panel. Each read
//! is gated by the caller's manifest; an absent action is omitted, a refusal is shown verbatim.

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::ApiError;
use crate::screens::v2_data::read_rows;
use crate::state::AppCtx;

/// One supplementary read. `title` names the route's walk screen; `actions` are the served read
/// actions the walk screen calls there. `inputs` optionally names the input an action takes (for
/// example the route's programme id); an action with no entry sends `{}`.
#[component]
pub fn WalkReads(
    title: String,
    actions: Vec<&'static str>,
    #[prop(optional)] inputs: Vec<(&'static str, Value)>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let reads = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        let actions = actions.clone();
        let inputs = inputs.clone();
        async move {
            let mut out: Vec<(String, Result<Vec<Value>, ApiError>)> = Vec::new();
            for action in actions {
                if !ctx.has_action(action) {
                    continue;
                }
                let input = inputs
                    .iter()
                    .find(|(name, _)| *name == action)
                    .map(|(_, value)| value.clone())
                    .unwrap_or_else(|| json!({}));
                let result = read_rows(&client, action, input).await;
                out.push((action.to_owned(), result));
            }
            out
        }
    });

    let label = title.clone();
    view! {
        <section class="walk-reads" data-testid="walk-reads" aria-label=label>
            <div class="row-title">{title}</div>
            <p class="muted">"the walk screen's reads on this route"</p>
            <div class="walk-reads-body">
                {move || match reads.get() {
                    None => view! { <p class="muted">"Reading…"</p> }.into_any(),
                    Some(rows) if rows.is_empty() => view! {
                        <p class="muted" role="note">
                            "These reads are not in this role's manifest; they appear when the role grants them."
                        </p>
                    }.into_any(),
                    Some(rows) => view! {
                        <div class="walk-reads-body">
                            {rows.into_iter().map(|(action, result)| {
                                let line = match result {
                                    Ok(rows) => format!("{} row(s)", rows.len()),
                                    Err(error) => error.to_string(),
                                };
                                view! {
                                    <p class="muted mono" data-testid="walk-read-row">
                                        {action} " · " {line}
                                    </p>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any(),
                }}
            </div>
        </section>
    }
}
