//! Web design — `produce.redesign` over a stored captured-site document.
//!
//! The action loads the document's bytes hash-verified, buys one completion through the shared
//! inference transport and returns a typed redesign: a title, a summary and the ordered changes
//! (`id`, `section`, `instruction`, `rationale`). Nothing here is a fixture: the document list is
//! `documents.list`, the redesign is the action's own output, and a refusal is shown verbatim.
//!
//! The action arrives with the M5T content estate (#1725); until it is in the caller's manifest,
//! the pane renders its planned state and names the action it is waiting on.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::Planned;
use crate::state::AppCtx;

/// The action's own floor on a brief; the same words the server's 422 uses.
const MIN_BRIEF_CHARS: usize = 8;

/// One stored document, as `documents.list` projects it.
#[derive(Clone, Debug, Default, Deserialize)]
struct DocumentRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
}

/// The validated redesign, mirroring `RedesignOut`.
#[derive(Clone, Debug, Default, Deserialize)]
struct Redesign {
    #[serde(default)]
    title: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    changes: Vec<RedesignChange>,
}

/// One proposed change, mirroring `RedesignChangeOut`.
#[derive(Clone, Debug, Default, Deserialize)]
struct RedesignChange {
    #[serde(default)]
    id: String,
    #[serde(default)]
    section: String,
    #[serde(default)]
    instruction: String,
    #[serde(default)]
    rationale: String,
}

#[component]
pub fn DesignPane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let document = RwSignal::new(String::new());
    let brief = RwSignal::new(String::new());
    let constraints = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);
    let result = RwSignal::new(Option::<Redesign>::None);
    let busy = RwSignal::new(false);

    let documents = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("documents.list") {
                return Ok::<Vec<DocumentRow>, ApiError>(Vec::new());
            }
            let invocation = client
                .invoke(
                    "documents.list",
                    json!({ "page": { "limit": 100 } }),
                    InvokeOptions::default(),
                )
                .await?;
            let page: Page<DocumentRow> = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("documents: {error}")))?;
            Ok(page.items)
        }
    });

    let submit = move |_| {
        let brief_text = brief.get_untracked();
        if brief_text.trim().chars().count() < MIN_BRIEF_CHARS {
            notice.set(Some(format!(
                "a brief needs at least {MIN_BRIEF_CHARS} characters"
            )));
            return;
        }
        let document_id = document.get_untracked();
        if document_id.is_empty() {
            notice.set(Some(
                "Choose the captured-site document to redesign.".to_owned(),
            ));
            return;
        }
        let constraints: Vec<String> = constraints
            .get_untracked()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect();
        let mut input = json!({ "document_id": document_id, "brief": brief_text });
        if !constraints.is_empty() {
            input["constraints"] = json!(constraints);
        }
        busy.set(true);
        notice.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("produce.redesign", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => match serde_json::from_value::<Redesign>(invocation.output) {
                    Ok(redesign) => result.set(Some(redesign)),
                    Err(error) => {
                        notice.set(Some(format!("the redesign response: {error}")));
                    }
                },
                Err(error) => notice.set(Some(error.to_string())),
            }
            busy.set(false);
        });
    };

    view! {
        {move || {
            if !ctx.has_action("produce.redesign") {
                return view! {
                    <Planned
                        title="Web design is not in this role's manifest".to_owned()
                        detail="produce.redesign is not in this role's manifest; the pane appears when the M5T content estate lands (#1725).".to_owned()
                    />
                }
                .into_any();
            }
            view! {
                <section class="panel" aria-labelledby="studio-design-title" data-testid="studio-design">
                    <div class="panel-head">
                        <h2 id="studio-design-title">"Web design"</h2>
                        <p class="muted">
                            "Redesign a captured site: pick the stored document, describe the goal in a brief, and the action returns the ordered changes."
                        </p>
                    </div>
                    <label class="field">
                        <span>"Captured-site document"</span>
                        <select
                            data-testid="studio-design-document"
                            on:change=move |event| document.set(event_target_value(&event))
                        >
                            <option value="">"Choose a document…"</option>
                            {move || match documents.get() {
                                None => view! { <option disabled=true>"Reading the documents…"</option> }.into_any(),
                                Some(Err(error)) => view! {
                                    <option disabled=true>{format!("documents.list refused: {error}")}</option>
                                }.into_any(),
                                Some(Ok(rows)) => rows.into_iter().map(|row| view! {
                                    <option value=row.id.clone()>{row.title.clone()}</option>
                                }).collect_view().into_any(),
                            }}
                        </select>
                    </label>
                    <label class="field">
                        <span>"Brief"</span>
                        <textarea
                            class="mono" rows="4" minlength="8"
                            placeholder="What the redesign must achieve…"
                            data-testid="studio-design-brief"
                            on:input=move |event| brief.set(event_target_value(&event))
                        ></textarea>
                    </label>
                    <label class="field">
                        <span>"Constraints (one per line, optional)"</span>
                        <textarea
                            class="mono" rows="3"
                            placeholder="brand rules, claims to avoid, tone limits…"
                            data-testid="studio-design-constraints"
                            on:input=move |event| constraints.set(event_target_value(&event))
                        ></textarea>
                    </label>
                    <button
                        class="btn primary"
                        data-testid="studio-design-submit"
                        prop:disabled=move || busy.get()
                        on:click=submit
                    >
                        {move || if busy.get() { "Designing…" } else { "Propose a redesign" }}
                    </button>
                    {move || notice.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="studio-design-notice">{message}</p>
                    })}
                    {move || result.get().map(|redesign| view! {
                        <div data-testid="studio-design-result">
                            <h3>{redesign.title.clone()}</h3>
                            <p>{redesign.summary.clone()}</p>
                            {if redesign.changes.is_empty() {
                                view! { <p class="muted">"The redesign proposed no change."</p> }.into_any()
                            } else {
                                view! {
                                    <ol>
                                        {redesign.changes.into_iter().map(|change| view! {
                                            <li data-change-id=change.id.clone()>
                                                <p><strong>{change.section.clone()}</strong>" — "{change.instruction.clone()}</p>
                                                <p class="muted">{change.rationale.clone()}</p>
                                            </li>
                                        }).collect_view()}
                                    </ol>
                                }.into_any()
                            }}
                        </div>
                    })}
                </section>
            }
            .into_any()
        }}
    }
}
