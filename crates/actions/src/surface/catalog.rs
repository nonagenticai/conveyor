#![forbid(unsafe_code)]
//! The A2UI 1.0 Basic Catalog: constants, typed component builders and envelope constructors.
//!
//! This file is the one place raw `json!` component literals live. Every other module in
//! `surface` builds components through these typed functions, so the wire shape of each of the
//! 18 Basic Catalog components has exactly one definition (the same discipline as care-bus
//! `a2ui.rs`).

use serde_json::{Map, Value, json};

/// The A2UI wire version every document carries.
pub const VERSION: &str = "1.0";

/// The catalog identifier of the A2UI 1.0 Basic Catalog.
pub const BASIC_CATALOG_ID: &str =
    "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";

/// The 18 component names of the A2UI 1.0 Basic Catalog.
pub const COMPONENT_NAMES: [&str; 18] = [
    "Row",
    "Column",
    "List",
    "Card",
    "Tabs",
    "Modal",
    "Divider",
    "Text",
    "Image",
    "Icon",
    "Video",
    "AudioPlayer",
    "Button",
    "TextField",
    "CheckBox",
    "ChoicePicker",
    "Slider",
    "DateTimeInput",
];

/// The default text variant for body copy.
pub const TEXT_BODY: &str = "body";

/// The text variant for supporting captions and metadata.
pub const TEXT_CAPTION: &str = "caption";

/// Whether `name` is one of the 18 Basic Catalog component names.
pub fn is_component_name(name: &str) -> bool {
    COMPONENT_NAMES.contains(&name)
}

/// The canonical metadata reading direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Left-to-right.
    Ltr,
    /// Right-to-left.
    Rtl,
}

impl Direction {
    /// The wire spelling of the direction.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }

    /// The direction for a locale code: Arabic and Hebrew are right-to-left.
    pub fn for_locale(locale: &str) -> Self {
        match locale {
            "ar" | "he" => Self::Rtl,
            _ => Self::Ltr,
        }
    }
}

/// One tab of a [`tabs`] component: a title and the id of the panel component.
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    /// The tab label (a literal or a `@path` binding).
    pub title: Value,
    /// The component id of the tab panel.
    pub child: String,
}

/// Build a [`Tab`] entry from a title and a panel component id.
pub fn tab(title: impl Into<Value>, child: impl Into<String>) -> Tab {
    Tab {
        title: title.into(),
        child: child.into(),
    }
}

/// One option of a [`choice_picker`] component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceOption {
    /// The label shown beside the option.
    pub label: String,
    /// The value written to the data model when the option is selected.
    pub value: String,
}

/// Build a [`ChoiceOption`].
pub fn choice_option(label: impl Into<String>, value: impl Into<String>) -> ChoiceOption {
    ChoiceOption {
        label: label.into(),
        value: value.into(),
    }
}

/// How a [`choice_picker`] selects: one option (`mutuallyExclusive`) or many
/// (`multipleSelection`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceVariant {
    /// One option may be selected (rendered as radios).
    MutuallyExclusive,
    /// Several options may be selected (rendered as checkboxes).
    MultipleSelection,
}

impl ChoiceVariant {
    /// The wire spelling of the variant.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MutuallyExclusive => "mutuallyExclusive",
            Self::MultipleSelection => "multipleSelection",
        }
    }
}

/// A data-model binding: `{"@path": "/json/pointer"}`.
pub fn path(pointer: &str) -> Value {
    json!({"@path": pointer})
}

fn object(entries: &[(&str, Value)]) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert((*key).to_owned(), value.clone());
    }
    Value::Object(map)
}

/// An action-context object from key/value bindings or literals.
pub fn context(entries: &[(&str, Value)]) -> Value {
    object(entries)
}

/// A surface data-model object from key/value entries.
pub fn data_model(entries: &[(&str, Value)]) -> Value {
    object(entries)
}

fn id_list<S: AsRef<str>>(children: &[S]) -> Vec<Value> {
    children
        .iter()
        .map(|child| Value::from(child.as_ref()))
        .collect()
}

/// A `Row` container referencing child component ids.
pub fn row<S: AsRef<str>>(id: &str, children: &[S]) -> Value {
    json!({"id": id, "component": "Row", "children": id_list(children)})
}

/// A `Column` container referencing child component ids.
pub fn column<S: AsRef<str>>(id: &str, children: &[S]) -> Value {
    json!({"id": id, "component": "Column", "children": id_list(children)})
}

/// A `List` container referencing child component ids (`direction` is `vertical` or
/// `horizontal`).
pub fn list<S: AsRef<str>>(id: &str, direction: &str, children: &[S]) -> Value {
    json!({
        "id": id,
        "component": "List",
        "direction": direction,
        "children": id_list(children),
    })
}

/// A `Card` wrapping one child component id.
pub fn card(id: &str, child: &str) -> Value {
    json!({"id": id, "component": "Card", "child": child})
}

/// A `Tabs` component over its tab entries.
pub fn tabs(id: &str, entries: &[Tab]) -> Value {
    let entries: Vec<Value> = entries
        .iter()
        .map(|entry| json!({"title": entry.title.clone(), "child": entry.child.clone()}))
        .collect();
    json!({"id": id, "component": "Tabs", "tabs": entries})
}

/// A `Modal` over its trigger and content component ids.
pub fn modal(id: &str, trigger: &str, content: &str) -> Value {
    json!({
        "id": id,
        "component": "Modal",
        "trigger": trigger,
        "content": content,
    })
}

/// A horizontal `Divider`.
pub fn divider(id: &str) -> Value {
    json!({"id": id, "component": "Divider"})
}

/// A `Text` component with the default variant.
pub fn text(id: &str, text: impl Into<Value>) -> Value {
    let text = text.into();
    json!({"id": id, "component": "Text", "text": text})
}

/// A `Text` component with an explicit variant (`body`, `caption`, ...).
pub fn text_with_variant(id: &str, text: impl Into<Value>, variant: &str) -> Value {
    let text = text.into();
    json!({
        "id": id,
        "component": "Text",
        "text": text,
        "variant": variant,
    })
}

/// An `Image` component.
pub fn image(id: &str, url: impl Into<Value>, description: impl Into<Value>) -> Value {
    let url = url.into();
    let description = description.into();
    json!({
        "id": id,
        "component": "Image",
        "url": url,
        "description": description,
    })
}

/// An `Icon` component naming a catalog icon.
pub fn icon(id: &str, name: impl Into<Value>) -> Value {
    let name = name.into();
    json!({"id": id, "component": "Icon", "name": name})
}

/// A `Video` component.
pub fn video(id: &str, url: impl Into<Value>, description: impl Into<Value>) -> Value {
    let url = url.into();
    let description = description.into();
    json!({
        "id": id,
        "component": "Video",
        "url": url,
        "description": description,
    })
}

/// A `Video` component with a poster URL.
pub fn video_with_poster(
    id: &str,
    url: impl Into<Value>,
    poster: impl Into<Value>,
    description: impl Into<Value>,
) -> Value {
    let url = url.into();
    let poster = poster.into();
    let description = description.into();
    json!({
        "id": id,
        "component": "Video",
        "url": url,
        "posterUrl": poster,
        "description": description,
    })
}

/// An `AudioPlayer` component.
pub fn audio_player(id: &str, url: impl Into<Value>, description: impl Into<Value>) -> Value {
    let url = url.into();
    let description = description.into();
    json!({
        "id": id,
        "component": "AudioPlayer",
        "url": url,
        "description": description,
    })
}

/// A `Button` whose click emits `event` with the resolved `context` object.
pub fn button(id: &str, child: &str, event: &str, context: Value) -> Value {
    json!({
        "id": id,
        "component": "Button",
        "child": child,
        "action": {"event": {"name": event, "context": context}},
    })
}

/// A `Button` with an explicit presentation variant.
pub fn button_with_variant(
    id: &str,
    child: &str,
    event: &str,
    context: Value,
    variant: &str,
) -> Value {
    json!({
        "id": id,
        "component": "Button",
        "child": child,
        "variant": variant,
        "action": {"event": {"name": event, "context": context}},
    })
}

/// A `TextField` bound to `value` (normally a [`path`] binding).
pub fn text_field(
    id: &str,
    label: impl Into<Value>,
    value: Value,
    placeholder: Option<&str>,
) -> Value {
    let label = label.into();
    let mut component = json!({
        "id": id,
        "component": "TextField",
        "label": label,
        "value": value,
    });
    if let Some(placeholder) = placeholder {
        component["placeholder"] = Value::from(placeholder);
    }
    component
}

/// A `TextField` with an explicit variant (`shortText`, `longText`, `number`, ...).
pub fn text_field_with_variant(
    id: &str,
    label: impl Into<Value>,
    value: Value,
    placeholder: Option<&str>,
    variant: &str,
) -> Value {
    let mut component = text_field(id, label, value, placeholder);
    component["variant"] = Value::from(variant);
    component
}

/// A `CheckBox` whose boolean value is bound through `value`.
pub fn checkbox(id: &str, label: impl Into<Value>, value: impl Into<Value>) -> Value {
    let label = label.into();
    let value = value.into();
    json!({
        "id": id,
        "component": "CheckBox",
        "label": label,
        "value": value,
    })
}

/// A `ChoicePicker` over `options`, bound to `value`.
pub fn choice_picker(
    id: &str,
    label: impl Into<Value>,
    options: &[ChoiceOption],
    value: impl Into<Value>,
    variant: ChoiceVariant,
) -> Value {
    let label = label.into();
    let value = value.into();
    let options: Vec<Value> = options
        .iter()
        .map(|option| json!({"label": option.label.clone(), "value": option.value.clone()}))
        .collect();
    json!({
        "id": id,
        "component": "ChoicePicker",
        "label": label,
        "options": options,
        "value": value,
        "variant": variant.as_str(),
    })
}

/// A `Slider` with bounds `min`/`max` and optional `steps`, bound to `value`.
pub fn slider(
    id: &str,
    label: impl Into<Value>,
    min: f64,
    max: f64,
    steps: Option<f64>,
    value: impl Into<Value>,
) -> Value {
    let label = label.into();
    let value = value.into();
    let mut component = json!({
        "id": id,
        "component": "Slider",
        "label": label,
        "min": min,
        "max": max,
        "value": value,
    });
    if let Some(steps) = steps {
        component["steps"] = json!(steps);
    }
    component
}

/// A `DateTimeInput` bound to `value`, selecting a date, a time, or both.
pub fn date_time_input(
    id: &str,
    label: impl Into<Value>,
    value: impl Into<Value>,
    enable_date: bool,
    enable_time: bool,
) -> Value {
    let label = label.into();
    let value = value.into();
    json!({
        "id": id,
        "component": "DateTimeInput",
        "label": label,
        "value": value,
        "enableDate": enable_date,
        "enableTime": enable_time,
    })
}

/// A complete `createSurface` document with the canonical `{locale, direction}` metadata.
pub fn create_surface(
    surface_id: &str,
    locale: &str,
    direction: Direction,
    components: Vec<Value>,
    data_model: Value,
) -> Value {
    json!({
        "version": VERSION,
        "createSurface": {
            "surfaceId": surface_id,
            "catalogId": BASIC_CATALOG_ID,
            "metadata": {
                "locale": locale,
                "direction": direction.as_str(),
            },
            "components": components,
            "dataModel": data_model,
        },
    })
}

/// An `updateComponents` envelope replacing or adding components on a surface.
pub fn update_components(surface_id: &str, components: Vec<Value>) -> Value {
    json!({
        "version": VERSION,
        "updateComponents": {
            "surfaceId": surface_id,
            "components": components,
        },
    })
}

/// An `updateDataModel` envelope writing `value` at the JSON pointer `path` (usually `/`).
pub fn update_data_model(surface_id: &str, path: &str, value: Value) -> Value {
    json!({
        "version": VERSION,
        "updateDataModel": {
            "surfaceId": surface_id,
            "path": path,
            "value": value,
        },
    })
}

/// A `deleteSurface` envelope.
pub fn delete_surface(surface_id: &str) -> Value {
    json!({
        "version": VERSION,
        "deleteSurface": {"surfaceId": surface_id},
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::surface::validate::validate;
    use serde_json::json;

    #[test]
    fn the_catalog_lists_the_eighteen_basic_components() {
        assert_eq!(COMPONENT_NAMES.len(), 18);
        let unique: HashSet<&str> = COMPONENT_NAMES.iter().copied().collect();
        assert_eq!(unique.len(), 18);
        for name in COMPONENT_NAMES {
            assert!(
                is_component_name(name),
                "{name} must be a catalog component"
            );
        }
        assert!(!is_component_name("Sparkline"));
    }

    #[test]
    fn every_component_builder_emits_a_valid_document() {
        let components = vec![
            column(
                "root",
                &[
                    "row", "list", "card", "tabs", "modal", "divider", "text", "image", "icon",
                    "video", "audio", "button", "field", "check", "choice", "slider", "when",
                ],
            ),
            row("row", &["row-text"]),
            text("row-text", "Row text"),
            list("list", "vertical", &["list-text"]),
            text("list-text", "List text"),
            card("card", "card-text"),
            text("card-text", "Card text"),
            tabs(
                "tabs",
                &[tab("First", "tab-panel"), tab("Second", "tab-two")],
            ),
            text("tab-panel", "First panel"),
            text("tab-two", "Second panel"),
            modal("modal", "modal-trigger", "modal-content"),
            text("modal-trigger", "Open"),
            text("modal-content", "Content"),
            divider("divider"),
            text("text", path("/greeting")),
            image("image", "/assets/logo.png", "Logo"),
            icon("icon", "check"),
            video("video", "https://example.com/demo.mp4", "Demo"),
            audio_player("audio", "/assets/tone.wav", "Tone"),
            button(
                "button",
                "button-label",
                "open",
                context(&[("url", Value::from("/home"))]),
            ),
            text("button-label", "Open"),
            text_field("field", "Name", path("/name"), Some("Your name")),
            checkbox("check", "Agree", path("/agree")),
            choice_picker(
                "choice",
                "Pick one",
                &[choice_option("One", "one")],
                path("/choice"),
                ChoiceVariant::MutuallyExclusive,
            ),
            slider("slider", "Amount", 0.0, 10.0, Some(1.0), path("/amount")),
            date_time_input("when", "When", path("/when"), true, false),
        ];
        let names: HashSet<String> = components
            .iter()
            .filter_map(|component| component.get("component").and_then(Value::as_str))
            .map(str::to_owned)
            .collect();
        assert_eq!(names.len(), 18);
        for name in COMPONENT_NAMES {
            assert!(names.contains(name), "missing builder coverage for {name}");
        }

        let document = create_surface(
            "surface-all",
            "en",
            Direction::Ltr,
            components,
            data_model(&[
                ("greeting", Value::from("Hello")),
                ("name", Value::from("")),
                ("agree", Value::from(false)),
                ("choice", Value::Array(Vec::new())),
                ("amount", Value::from(0_i64)),
                ("when", Value::from("")),
            ]),
        );
        assert_eq!(validate(&document), Ok(()));
    }

    #[test]
    fn envelopes_carry_the_canonical_wire_fields() {
        let document = create_surface(
            "s-1",
            "en",
            Direction::Ltr,
            vec![text("root", "Hi")],
            data_model(&[]),
        );
        assert_eq!(document["version"], "1.0");
        assert_eq!(document["createSurface"]["surfaceId"], "s-1");
        assert_eq!(document["createSurface"]["catalogId"], BASIC_CATALOG_ID);
        assert_eq!(document["createSurface"]["metadata"]["locale"], "en");
        assert_eq!(document["createSurface"]["metadata"]["direction"], "ltr");
        assert_eq!(document["createSurface"]["dataModel"], json!({}));
        assert_eq!(path("/objective"), json!({"@path": "/objective"}));
        assert_eq!(context(&[]), json!({}));
        assert_eq!(Direction::for_locale("ar"), Direction::Rtl);
        assert_eq!(Direction::for_locale("he"), Direction::Rtl);
        assert_eq!(Direction::for_locale("en"), Direction::Ltr);

        let update = update_components("s-1", vec![text("t", "Hi")]);
        assert_eq!(update["version"], "1.0");
        assert_eq!(update["updateComponents"]["surfaceId"], "s-1");
        let patch = update_data_model("s-1", "/objective", Value::from("Ship it"));
        assert_eq!(patch["updateDataModel"]["surfaceId"], "s-1");
        assert_eq!(patch["updateDataModel"]["path"], "/objective");
        assert_eq!(patch["updateDataModel"]["value"], "Ship it");
        let delete = delete_surface("s-1");
        assert_eq!(delete["deleteSurface"]["surfaceId"], "s-1");
    }
}
