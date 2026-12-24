//! Copilot — the canvas home and the no-surface fallback (S12 screen 10, SPEC_V2 §6.9).
//!
//! The chat itself is the shell's persistent right rail (`screens::chat::ChatRail`): list,
//! recipient, turns, composer and proposals. This screen is the `/copilot` canvas home — start
//! or select a conversation — and the action-name chip panel is shown only as the no-surface
//! fallback: when the active conversation has a surface, the shell's canvas host renders that
//! surface in the middle instead. Turn rendering is the rail's own [`TurnList`] component, so the
//! two cannot drift.
//!
//! The chat transport is a route, not an action (`POST /api/copilot/conversations`,
//! `POST …/{id}/turns`, `GET …/turns`); a proposal is an ordinary `approval` row decided in the
//! rail with `approvals.decide` — the same primitive every other channel answers.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::Value;

use crate::api::ApiError;
use crate::components::{ErrorPanel, short_id};
use crate::screens::chat::{Turn, TurnList, create_conversation, fetch_turns};
use crate::state::AppCtx;

#[derive(Clone, Debug, Deserialize)]
struct CopilotAction {
    name: String,
}

#[derive(Clone, Debug, Deserialize)]
struct ActionSurface {
    #[serde(default)]
    actions: Vec<CopilotAction>,
}

fn parse<T: serde::de::DeserializeOwned>(value: Value, what: &str) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(|error| ApiError::Network(format!("{what}: {error}")))
}

#[component]
pub fn CopilotScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let notice = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);

    // The action-name allowlist is the no-surface fallback panel.
    let surface = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        async move {
            let surface: ActionSurface =
                parse(client.get("/api/copilot/actions").await?, "copilot actions")?;
            let mut names: Vec<String> = surface
                .actions
                .into_iter()
                .map(|action| action.name)
                .collect();
            names.sort();
            Ok::<Vec<String>, ApiError>(names)
        }
    });
    let retry_surface = Callback::new(move |_| surface.refetch());

    // The active conversation's turns, from the same shared loader the rail uses.
    let turns = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _events = ctx.conversation_events.get();
        let id = ctx.conversation.get();
        let client = ctx.client();
        async move {
            let items: Vec<Turn> = match id {
                Some(id) => fetch_turns(&client, &id).await?,
                None => Vec::new(),
            };
            Ok::<Vec<Turn>, ApiError>(items)
        }
    });
    let retry_turns = Callback::new(move |_| turns.refetch());

    let refresh = Callback::new(move |_: ()| {
        surface.refetch();
        turns.refetch();
        ctx.conversation_events.update(|count| *count += 1);
    });

    let start = Callback::new(move |_: ()| {
        let ctx = ctx;
        busy.set(true);
        notice.set(None);
        ctx.chat_proposal.set(None);
        leptos::task::spawn_local(async move {
            match create_conversation(ctx, None, None).await {
                Ok(id) => {
                    ctx.conversation.set(Some(id));
                    ctx.conversation_events.update(|count| *count += 1);
                    notice.set(None);
                }
                Err(error) => notice.set(Some(error)),
            }
            busy.set(false);
        });
    });

    view! {
        <section class="screen">
            <header class="screen-head" style="flex-wrap:wrap">
                <div>
                    <h1>"Copilot"</h1>
                    <p class="muted">"A conversation over the same action registry the board uses; a proposal is an approval, decided by the same primitive."</p>
                </div>
                <div class="filterbar">
                    <button class="btn primary" on:click=move |_| start.run(()) disabled=move || busy.get()>
                        {move || if ctx.conversation.get().is_some() { "New conversation" } else { "Start a conversation" }}
                    </button>
                    <button class="btn" on:click=move |_| refresh.run(())>"Refresh"</button>
                </div>
            </header>
            {move || notice.get().map(|message| view! {
                <div class="callout warn" role="status"><p>{message}</p></div>
            })}
            <div class="split">
                <div>
                    {move || match ctx.conversation.get() {
                        None => view! {
                            <div class="panel" role="status">
                                <h2>"No conversation open"</h2>
                                <p class="muted">"Start one; the copilot answers through the same action registry, and anything that needs a decision becomes an approval."</p>
                                <button class="btn primary" on:click=move |_| start.run(())>"Start a conversation"</button>
                            </div>
                        }.into_any(),
                        Some(id) => view! {
                            <section class="panel">
                                <div class="ph">
                                    <span>"Conversation"</span>
                                    <span class="muted mono">{short_id(Some(&id))}</span>
                                </div>
                                <p class="muted">"The conversation lives in the chat rail; this is the canvas home while no surface is shown."</p>
                                {move || match turns.get() {
                                    None => view! { <p class="muted">"Reading turns…"</p> }.into_any(),
                                    Some(Err(error)) => view! {
                                        <ErrorPanel error=error on_retry=retry_turns/>
                                    }.into_any(),
                                    Some(Ok(items)) => view! { <TurnList turns=items/> }.into_any(),
                                }}
                            </section>
                        }.into_any(),
                    }}
                </div>
                <div>
                    <section class="panel">
                        <div class="ph">
                            <span>"Surface"</span>
                            <span class="muted">
                                {move || match surface.get() {
                                    Some(Ok(names)) => names.len().to_string(),
                                    _ => "—".to_owned(),
                                }}
                            </span>
                        </div>
                        <p class="muted">"What the copilot may propose in this tenant; the allowlist is the authorization."</p>
                        {move || match surface.get() {
                            None => view! { <p class="muted">"Reading the copilot surface…"</p> }.into_any(),
                            Some(Err(error)) => view! {
                                <ErrorPanel error=error on_retry=retry_surface/>
                            }.into_any(),
                            Some(Ok(names)) => view! {
                                <div class="chips">
                                    {names.into_iter().map(|name| view! {
                                        <span class="chip mono">{name}</span>
                                    }).collect_view()}
                                </div>
                            }.into_any(),
                        }}
                    </section>
                </div>
            </div>
        </section>
    }
}
