//! The Search destination panel (#3547 BGG.7): one `search.query` read over governed assets,
//! cards and catalogue entries, grouped by arm with links to the records that have a page.

use std::cell::RefCell;

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::model::search::{self as model, Filters};
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::input::{self, InputSpec};
use crate::ui::tokens::Tokens;

const ACTION: &str = "search.query";

#[derive(Default)]
struct SearchState {
    input: Option<Entity>,
    draft: String,
    generation: u64,
    clicked: bool,
    pending: bool,
    notice: Option<String>,
    result: Option<Result<Vec<Value>, String>>,
}

thread_local! {
    static SEARCH: RefCell<SearchState> = RefCell::new(SearchState::default());
}

fn with<R>(f: impl FnOnce(&mut SearchState) -> R) -> R {
    SEARCH.with(|state| f(&mut state.borrow_mut()))
}

/// Clears the panel when a different destination opens or the screen closes.
pub(super) fn reset() {
    // A reply from the previous screen must never replace a new local result.
    with(|state| {
        *state = SearchState {
            generation: state.generation + 1,
            ..default()
        }
    });
}

/// Search only the bundled records and only the text the hit can display.
/// Never route a demo query through the platform bridge.
fn demo_hits(query: &str) -> Vec<Value> {
    let needle = query.to_lowercase();
    let mut hits = Vec::new();
    for (action, arm, kind) in [
        ("requirements.list", "governed_asset", "requirement"),
        ("governed_assets.list", "governed_asset", "asset"),
        (
            "architecture.repository_search",
            "governed_asset",
            "artifact",
        ),
        ("", "card", "card"),
        ("catalogues.list", "catalogue_entry", "catalogue"),
        ("job_catalogue.list", "catalogue_entry", "job"),
    ] {
        let data = if arm == "card" {
            super::demo::read_get("/api/boards/access/cards")
        } else {
            super::demo::read_output(action)
        };
        let Some(data) = data else { continue };
        for row in super::screens::rows(data.get("output").unwrap_or(&data)) {
            let hit = json!({
                "entity_type": arm, "id": row["id"],
                "kind": row.get("card_type_code").or_else(||row.get("artifact_kind")).and_then(Value::as_str).unwrap_or(kind),
                "title": row.get("title").or_else(||row.get("name")),
                "key": row.get("key").or_else(||row.get("id")), "status": row["status"],
            });
            let text =
                format!("{} {}", model::hit_title(&hit), model::hit_detail(&hit)).to_lowercase();
            if needle.split_whitespace().all(|word| text.contains(word)) {
                hits.push(hit);
                if hits.len() == 50 {
                    return hits;
                }
            }
        }
    }
    hits
}

/// Draws the search form and the settled result, if any.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    if super::state::session_changed() {
        reset();
        return;
    }
    let demo = super::state::is_demo();
    if demo {
        line(
            commands,
            parent,
            tokens,
            "dest.search.demo",
            "Search fictional records locally. Try authentication, REQ-07 or architect.",
        );
    } else if !runtime::granted(ACTION) {
        line(
            commands,
            parent,
            tokens,
            "dest.search.planned",
            "search.query is not in this role's manifest. The page appears when the action lands, not before.",
        );
        return;
    }
    let (draft, notice, pending, result) = with(|state| {
        (
            state.draft.clone(),
            state.notice.clone(),
            state.pending,
            state.result.clone(),
        )
    });
    let (_, editable) = input::spawn_input(
        commands,
        parent,
        tokens,
        &InputSpec {
            key: "dest.search.query".into(),
            label: "Query".into(),
            hint: "A title, a key or a phrase (at most 200 characters).".into(),
            initial: draft,
            multiline: false,
        },
    );
    with(|state| state.input = Some(editable));
    let submit = button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key: "dest.search.submit".into(),
            label: "Search".into(),
            kind: ButtonKind::Primary,
        },
    );
    commands.entity(submit).observe(move |_: On<Activate>| {
        if demo == super::state::is_demo() && !super::state::session_changed() {
            with(|state| state.clicked = true);
        }
    });
    if let Some(notice) = notice {
        line(commands, parent, tokens, "dest.search.notice", notice);
        return;
    }
    if pending {
        line(
            commands,
            parent,
            tokens,
            "dest.search.loading",
            "Searching search.query…",
        );
        return;
    }
    let Some(result) = result else {
        return;
    };
    match result {
        Err(problem) => {
            line(
                commands,
                parent,
                tokens,
                "dest.search.problem",
                format!("search.query refused · {problem}"),
            );
        }
        Ok(hits) => {
            line(
                commands,
                parent,
                tokens,
                "dest.search.count",
                if demo {
                    format!("{} local demo results", hits.len())
                } else {
                    format!(
                        "{} results · scores compare only within one response",
                        hits.len()
                    )
                },
            );
            if hits.is_empty() {
                line(
                    commands,
                    parent,
                    tokens,
                    "dest.search.empty",
                    "No matching record.",
                );
                return;
            }
            let mut index = 0usize;
            for (group_index, (label, rows)) in model::grouped(&hits).into_iter().enumerate() {
                line(
                    commands,
                    parent,
                    tokens,
                    &format!("dest.search.group.{group_index}"),
                    label,
                );
                for hit in rows {
                    let i = index;
                    index += 1;
                    let title = model::hit_title(hit);
                    let detail = model::hit_detail(hit);
                    let text = if detail.is_empty() {
                        title
                    } else {
                        format!("{title} · {detail}")
                    };
                    line(
                        commands,
                        parent,
                        tokens,
                        &format!("dest.search.hit.{i}"),
                        text,
                    );
                    if let Some(route) = model::hit_route(hit) {
                        let open = button::spawn_button(
                            commands,
                            parent,
                            tokens,
                            &ButtonSpec {
                                key: format!("dest.search.open.{i}"),
                                label: format!("Open {route}"),
                                kind: ButtonKind::Ghost,
                            },
                        );
                        commands.entity(open).observe(move |_: On<Activate>| {
                            if demo != super::state::is_demo() || super::state::session_changed() {
                                return;
                            }
                            let mut current = runtime::route_now();
                            current.dest = Some(route.clone());
                            current.level = None;
                            current.room = None;
                            runtime::write_route(current);
                        });
                    }
                }
            }
        }
    }
}

/// Mirrors the typed text into the panel state so a rebuild keeps it.
pub(super) fn track(inputs: Query<&EditableText>) {
    let Some(entity) = with(|state| state.input) else {
        return;
    };
    let Ok(text) = inputs.get(entity) else {
        return;
    };
    let value = text.value().to_string();
    with(|state| {
        if state.draft != value {
            state.draft = value;
        }
    });
}

/// Sends the query when the Search control is activated, clearing input focus first so the
/// screen rebuild that shows the result is not deferred as mid-typing.
pub(super) fn poll(inputs: Query<&EditableText>, mut focus: ResMut<InputFocus>) {
    let clicked = with(|state| {
        let clicked = state.clicked;
        state.clicked = false;
        clicked
    });
    if !clicked {
        return;
    }
    focus.clear();
    let (input, draft) = with(|state| (state.input, state.draft.clone()));
    let raw = input
        .and_then(|entity| inputs.get(entity).ok().map(|text| text.value().to_string()))
        .unwrap_or(draft);
    let validated = model::validate_query(&raw);
    if super::state::session_changed() {
        reset();
        return;
    }
    if super::state::is_demo() {
        with(|state| {
            state.generation += 1;
            state.pending = false;
            state.draft = raw;
            state.notice = None;
            state.result = match validated {
                Ok(query) => Some(Ok(demo_hits(&query))),
                Err(notice) => {
                    state.notice = Some(notice);
                    None
                }
            };
        });
        super::state::touch();
        return;
    }
    let Some(session) = runtime::session_key() else {
        with(|state| {
            state.notice = Some("Sign in to search this tenant.".into());
            state.result = None;
        });
        super::state::touch();
        return;
    };
    match validated {
        Err(notice) => {
            with(|state| {
                state.draft = raw;
                state.notice = Some(notice);
                state.result = None;
            });
            super::state::touch();
        }
        Ok(query) => {
            let generation = with(|state| {
                state.generation += 1;
                state.draft = query.clone();
                state.notice = None;
                state.pending = true;
                state.result = None;
                state.generation
            });
            super::state::touch();
            let body = model::input(&query, Filters::default());
            spawn_local(async move {
                let outcome = if runtime::session_key() != Some(session.clone())
                    || !runtime::granted(ACTION)
                {
                    Err("The active tenant or role changed.".to_string())
                } else {
                    runtime::invoke_action(ACTION, body, None, None)
                        .await
                        .map(|out| {
                            super::screens::rows(&out)
                                .into_iter()
                                .cloned()
                                .collect::<Vec<Value>>()
                        })
                        .map_err(|problem| problem.text())
                };
                let current = runtime::session_key();
                let applied = with(|state| {
                    if current == Some(session) && state.generation == generation {
                        state.pending = false;
                        state.result = Some(outcome);
                        true
                    } else {
                        false
                    }
                });
                if applied {
                    super::state::touch();
                }
            });
        }
    }
}

fn line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
) -> Entity {
    let entity = style::spawn_line(commands, parent, tokens, TextRole::Body, text);
    commands.entity(entity).insert(UiKey::new(key));
    entity
}
