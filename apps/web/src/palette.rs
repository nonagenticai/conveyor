//! The ⌘K palette: every destination and every role-filtered action in one list.
//!
//! The destinations are `status::NAV` itself, gated by the manifest, so the palette and the
//! sidebar cannot drift. The action list is the same role-filtered manifest the server serves,
//! so an action this role cannot invoke is never offered. A bounded first page keeps the list
//! light; `Show 100 more` and the query reach the rest. Picking an action opens its
//! `actions.describe` schema as a typed sheet; anything a screen does not expose is one
//! keystroke away.

use leptos::prelude::*;
use leptos_router::components::A;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::sheet::ActionSheet;
use crate::state::AppCtx;
use crate::status::{NAV, permitted};

#[component]
pub fn Palette() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = RwSignal::new(String::new());
    let action_limit = RwSignal::new(50_usize);
    let selected = RwSignal::new(None::<String>);
    let input_ref = NodeRef::<leptos::html::Input>::new();

    let keydown =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            if (event.meta_key() || event.ctrl_key()) && event.key().eq_ignore_ascii_case("k") {
                event.prevent_default();
                ctx.palette_open.update(|open| *open = !*open);
            } else if event.key() == "Escape" {
                ctx.palette_open.set(false);
            }
        });
    if let Some(window) = web_sys::window() {
        let _ =
            window.add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref());
    }
    // The palette is mounted once for the app's lifetime; the listener is deliberately
    // forgotten rather than moved into `on_cleanup` (which requires Send + Sync, and a
    // `Closure` over a DOM callback is neither).
    keydown.forget();

    Effect::new(move |_| {
        if ctx.palette_open.get() {
            if let Some(input) = input_ref.get() {
                let _ = input.focus();
            }
        } else {
            selected.set(None);
            query.set(String::new());
            action_limit.set(50);
        }
    });

    let on_query = move |event: web_sys::Event| {
        query.set(input_value(&event));
        action_limit.set(50);
    };
    let close = move |_| ctx.palette_open.set(false);

    view! {
        {move || ctx.palette_open.get().then(|| {
            let filter = query.get().to_lowercase();
            // The destinations are the shell's own table, gated by the manifest, so the palette
            // and the sidebar cannot drift. A group with no permitted match is omitted.
            let groups: Vec<(&'static str, Vec<(&'static str, &'static str)>)> = NAV
                .iter()
                .map(|group| {
                    let items = group
                        .items
                        .iter()
                        .filter(|dest| permitted(&ctx, dest.gate))
                        .filter(|dest| {
                            filter.is_empty()
                                || dest.label.to_lowercase().contains(&filter)
                                || dest.href.to_lowercase().contains(&filter)
                        })
                        .map(|dest| (dest.label, dest.href))
                        .collect::<Vec<_>>();
                    (group.label, items)
                })
                .filter(|(_, items)| !items.is_empty())
                .collect();
            // The map is a command, not a route: it opens the shell's destination overlay
            // (#1456 P5) without adding a path the census would have to carry.
            let map_matches = filter.is_empty() || "destination map".contains(&filter);
            let records_matches = filter.is_empty() || "records".contains(&filter);
            let all_actions: Vec<String> = ctx
                .action_names()
                .into_iter()
                .filter(|name| filter.is_empty() || name.to_lowercase().contains(&filter))
                .collect();
            let total_actions = all_actions.len();
            let actions: Vec<String> = all_actions
                .into_iter()
                .take(action_limit.get())
                .collect();
            let shown_actions = actions.len();
            let hidden_actions = total_actions - shown_actions;
            view! {
                <div class="palette-backdrop" on:click=close>
                    <div class="palette" on:click=move |event| event.stop_propagation()>
                        <input
                            node_ref=input_ref
                            class="palette-input"
                            type="text"
                            placeholder="Search screens and actions…"
                            prop:value=move || query.get()
                            on:input=on_query
                        />
                        {move || match selected.get() {
                            None => view! {
                                <div class="palette-list">
                                    {groups.iter().map(|(label, items)| view! {
                                        <h3>{*label}</h3>
                                        {items.iter().copied().map(|(name, path)| view! {
                                            <A href=path>
                                                <span
                                                    class="palette-item"
                                                    on:click=move |_| ctx.palette_open.set(false)
                                                >
                                                    <span>{name}</span>
                                                    <span class="muted mono">{path}</span>
                                                </span>
                                            </A>
                                        }).collect_view()}
                                    }).collect_view()}
                                    {map_matches.then(|| view! {
                                        <button
                                            class="palette-item"
                                            data-testid="palette-map"
                                            on:click=move |_| {
                                                ctx.palette_open.set(false);
                                                ctx.map_open.set(true);
                                            }
                                        >
                                            <span>"Destination map"</span>
                                            <span class="muted mono">"every destination"</span>
                                        </button>
                                    })}
                                    {records_matches.then(|| view! {
                                        <button
                                            class="palette-item"
                                            data-testid="palette-records"
                                            on:click=move |_| {
                                                ctx.palette_open.set(false);
                                                ctx.records_open.set(true);
                                            }
                                        >
                                            <span>"Records"</span>
                                            <span class="muted mono">"any kind, any id"</span>
                                        </button>
                                    })}
                                    <h3>"Actions · the served manifest"</h3>
                                    {actions.iter().cloned().map(|name| {
                                        let selected_name = name.clone();
                                        view! {
                                            <button
                                                class="palette-item"
                                                data-testid="palette-action"
                                                on:click=move |_| {
                                                    selected.set(Some(selected_name.clone()));
                                                }
                                            >
                                                <span class="mono">{name}</span>
                                            </button>
                                        }
                                    }).collect_view()}
                                    {(hidden_actions > 0).then(|| view! {
                                        <button
                                            class="palette-item"
                                            data-testid="palette-show-more"
                                            on:click=move |_| action_limit.update(|limit| *limit += 100)
                                        >
                                            <span>"Show 100 more"</span>
                                            <span class="muted mono">{format!("{shown_actions} of {total_actions}")}</span>
                                        </button>
                                    })}
                                </div>
                            }.into_any(),
                            Some(name) => view! {
                                <div class="palette-action">
                                    <button class="btn" on:click=move |_| selected.set(None)>"Back"</button>
                                    <ActionSheet
                                        action=name
                                        binding=None
                                        on_refresh=None
                                        on_close=Callback::new(move |_| selected.set(None))
                                    />
                                </div>
                            }.into_any(),
                        }}
                    </div>
                </div>
            }
        })}
    }
}

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}
