//! `RecordPicker` — a person chooses a record by name; the form sends its id (#4711).
//!
//! Which list a field reads, and the words around it, are `record_picker.rs`'s; this component
//! reads that list and renders its states: reading, choose another field first, not readable by
//! this role, failed with a retry, empty, and the choice itself.

use std::collections::HashMap;

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, Client};
use crate::record_picker::{ReadFrom, RecordSource, option_of, source_for};
use crate::screens::v2_data::{get_all_pages, read_all_rows};
use crate::state::AppCtx;

/// A longer list gets a search box above it.
const SEARCH_FROM: usize = 12;

#[derive(Clone, Debug)]
enum Listed {
    /// The list needs another field of the form that is still empty.
    Waiting,
    /// This role's manifest does not carry the list action.
    NotReadable,
    Options(Vec<(String, String)>),
}

async fn load(
    client: Client,
    source: RecordSource,
    needed: Option<String>,
    readable: bool,
) -> Result<Listed, ApiError> {
    if !readable {
        return Ok(Listed::NotReadable);
    }
    let rows = match source.read {
        ReadFrom::Path(path) => get_all_pages(&client, path).await?,
        ReadFrom::Action { name, input } => {
            let mut input: Value = serde_json::from_str(input).unwrap_or_else(|_| json!({}));
            if let Some(property) = source.needs {
                let needed = needed.unwrap_or_default();
                if needed.is_empty() {
                    return Ok(Listed::Waiting);
                }
                input[property] = Value::String(needed);
            }
            read_all_rows(&client, name, input).await?
        }
    };
    Ok(Listed::Options(
        rows.iter()
            .filter_map(|row| option_of(&source, row))
            .collect(),
    ))
}

#[component]
pub fn RecordPicker(
    /// The select's element id, which the field's label names.
    id: String,
    property: String,
    source: RecordSource,
    required: bool,
    /// The form's text values: the chosen id is written under `property`.
    texts: RwSignal<HashMap<String, String>>,
    /// The value of the field this list needs, when the page already fills it.
    needed: Option<String>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let attempt = RwSignal::new(0u32);
    let search = RwSignal::new(String::new());
    let property = StoredValue::new(property);
    let id = StoredValue::new(id);

    // A memo, so typing elsewhere in the form does not read the list again.
    let needed = Memo::new(move |_| {
        source.needs.map(|field| {
            needed
                .clone()
                .unwrap_or_else(|| texts.with(|map| map.get(field).cloned().unwrap_or_default()))
        })
    });
    // A tranche belongs to one programme: another programme clears the choice.
    Effect::new(move |previous: Option<Option<String>>| {
        let now = needed.get();
        if previous.is_some_and(|previous| previous != now) {
            texts.update(|map| {
                map.remove(&property.get_value());
            });
        }
        now
    });

    let listed = LocalResource::new(move || {
        let _ = attempt.get();
        let needed = needed.get();
        let client = ctx.client();
        let readable = match source.read {
            ReadFrom::Action { name, .. } => ctx.has_action(name),
            ReadFrom::Path(_) => true,
        };
        async move { (needed.clone(), load(client, source, needed, readable).await) }
    });

    let note = move |text: String| {
        view! {
            <select id=id.get_value() disabled=true>
                <option value="">{text}</option>
            </select>
        }
    };

    move || match listed.get() {
        None => note(format!("Reading the {}…", source.many)).into_any(),
        // The answer belongs to an earlier choice of the field this list needs.
        Some((read_for, _)) if read_for != needed.get() => {
            note(format!("Reading the {}…", source.many)).into_any()
        }
        Some((_, Ok(Listed::Waiting))) => {
            let first = source
                .needs
                .and_then(source_for)
                .map_or("record", |needed| needed.one);
            note(format!("Choose a {first} first")).into_any()
        }
        Some((_, Ok(Listed::NotReadable))) => {
            note(format!("Your role cannot see the {}", source.many)).into_any()
        }
        Some((_, Err(error))) => view! {
            <div class="picker-problem" role="alert">
                <span>{format!("The {} did not load. {error}", source.many)}</span>
                <button
                    type="button"
                    class="btn small"
                    on:click=move |_| attempt.update(|count| *count += 1)
                >
                    "Try again"
                </button>
            </div>
        }
        .into_any(),
        Some((_, Ok(Listed::Options(options)))) if options.is_empty() => {
            note(format!("There are no {} yet", source.many)).into_any()
        }
        Some((_, Ok(Listed::Options(options)))) => {
            let searchable = options.len() > SEARCH_FROM;
            let empty_choice = if required {
                format!("Choose a {}…", source.one)
            } else {
                format!("No {}", source.one)
            };
            let shown = move || {
                let wanted = search.get().trim().to_lowercase();
                let chosen = texts
                    .with_untracked(|map| map.get(&property.get_value()).cloned())
                    .unwrap_or_default();
                options
                    .iter()
                    .filter(|(value, words)| {
                        // The current choice stays listed, or the search would silently drop it.
                        *value == chosen || words.to_lowercase().contains(&wanted)
                    })
                    .map(|(value, words)| {
                        let is_chosen = *value == chosen;
                        view! {
                            <option value=value.clone() prop:selected=is_chosen>
                                {words.clone()}
                            </option>
                        }
                    })
                    .collect_view()
            };
            view! {
                <div class="picker">
                    {searchable.then(|| view! {
                        <input
                            type="search"
                            placeholder=format!("Search the {}", source.many)
                            aria-label=format!("Search the {}", source.many)
                            prop:value=move || search.get()
                            on:input=move |event| search.set(event_target_value(&event))
                        />
                    })}
                    <select
                        id=id.get_value()
                        on:change=move |event| {
                            let value = event_target_value(&event);
                            texts.update(|map| {
                                map.insert(property.get_value(), value);
                            });
                        }
                    >
                        <option value="">{empty_choice}</option>
                        {shown}
                    </select>
                </div>
            }
            .into_any()
        }
    }
}
