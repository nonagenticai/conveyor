#![forbid(unsafe_code)]
//! The A2UI 1.0 Basic Catalog renderer.
//!
//! The pure half holds the catalog vocabulary, URL/class/icon allowlists and the stated error
//! messages; it compiles and is unit-tested on the host target. The wasm32 half renders all 18
//! Basic Catalog components from a parsed `SurfaceDocument`:
//!
//! `Row, Column, List, Card, Tabs, Modal, Divider, Text, Image, Icon, Video, AudioPlayer,
//! Button, TextField, CheckBox, ChoicePicker, Slider, DateTimeInput`.
//!
//! Containers address children by id; `Tabs` and `Modal` keep local state in Leptos signals;
//! inputs read their bound value from the reactive data model signal and write changes back to
//! it. Unknown component names, unknown icon names, dangling child ids and disallowed URLs
//! render a stated error in place of the component — never a panic, never a silent drop, never
//! `inner_html`.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::collections::HashMap;

use serde_json::Value;

use crate::surface::bind;

/// The A2UI wire version the renderer accepts.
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

/// Whether `name` is one of the 18 Basic Catalog component names.
pub fn is_component_name(name: &str) -> bool {
    COMPONENT_NAMES.contains(&name)
}

/// The component URL allowlist, identical to the backend validator, store sanitiser and API
/// `open` route check: absolute `http(s)://` URLs and root-relative `/…` paths, but never
/// `//host` or the backslash variant `/\host` (which browsers normalise into a
/// protocol-relative URL), and never whitespace or control characters.
pub fn url_is_allowed(url: &str) -> bool {
    if url.is_empty()
        || url
            .chars()
            .any(|character| character.is_control() || character.is_whitespace())
    {
        return false;
    }
    if url.starts_with("http://") || url.starts_with("https://") {
        return true;
    }
    if let Some(rest) = url.strip_prefix('/') {
        return !rest.starts_with('/') && !rest.starts_with('\\');
    }
    false
}

/// The class-name allowlist: a lowercase ASCII letter followed by lowercase letters, digits,
/// spaces, hyphens or underscores, at most 80 characters, without leading/trailing spaces.
pub fn class_is_allowed(class: &str) -> bool {
    if class.is_empty() || class.len() > 80 || class.trim() != class {
        return false;
    }
    let mut chars = class.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, ' ' | '-' | '_'))
}

/// A safe single class token derived from a component `variant` or `displayStyle`: ASCII
/// alphanumeric (plus `-`/`_`), starting with a letter, lowercased, at most 40 characters.
pub fn class_token(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 40 {
        return None;
    }
    if !trimmed
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
    {
        return None;
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    {
        return None;
    }
    Some(trimmed.to_ascii_lowercase())
}

/// The validated presentation class from `@metadata.extensions.html.class`, when present and
/// allowed. Any other value is ignored.
pub fn extension_class(component: &Value) -> Option<&str> {
    let class = component
        .get("@metadata")?
        .get("extensions")?
        .get("html")?
        .get("class")?
        .as_str()?;
    class_is_allowed(class).then_some(class)
}

/// Combine a base class list with the component's allowed presentation extension class.
pub fn with_extension_class(component: &Value, base: &str) -> String {
    match extension_class(component) {
        Some(extra) if !base.is_empty() => format!("{base} {extra}"),
        Some(extra) => extra.to_owned(),
        None => base.to_owned(),
    }
}

/// The fixed glyph registry: glyph keys and the text glyph each renders as a DOM text node
/// (the renderer never injects markup through `inner_html`).
const GLYPHS: &[(&str, char)] = &[
    ("screen", '\u{25AD}'),
    ("checklist", '\u{2611}'),
    ("gear", '\u{2699}'),
    ("shield", '\u{26E8}'),
    ("check", '\u{2713}'),
    ("rocket", '\u{25B2}'),
    ("record", '\u{25A4}'),
    ("network", '\u{2042}'),
    ("shield-check", '\u{2713}'),
    ("trend", '\u{2197}'),
    ("target", '\u{25CE}'),
    ("refresh-check", '\u{21BB}'),
    ("people", '\u{25CF}'),
    ("vote", '\u{2713}'),
    ("clock", '\u{25F7}'),
    ("blocks", '\u{25A6}'),
    ("safeguard", '\u{26E8}'),
    ("connect", '\u{21C4}'),
    ("search", '\u{2315}'),
    ("share-nodes", '\u{2042}'),
    ("copilot", '\u{2726}'),
    ("play", '\u{25B6}'),
    ("map-pin", '\u{2316}'),
    ("calendar", '\u{25A1}'),
    ("mail", '\u{2709}'),
    ("phone", '\u{260E}'),
    ("arrow-right", '\u{2192}'),
    ("download", '\u{2193}'),
    ("star", '\u{2605}'),
    ("sparkles", '\u{2726}'),
    ("quote", '\u{275D}'),
    ("chevron", '\u{203A}'),
    ("menu", '\u{2630}'),
];

/// The Basic Catalog Icon names mapped to the fixed glyph registry (mirrors the reference
/// renderers' `ICON_ALIASES`).
const ICON_ALIASES: &[(&str, &str)] = &[
    ("accountCircle", "people"),
    ("add", "sparkles"),
    ("arrowBack", "chevron"),
    ("arrowForward", "arrow-right"),
    ("attachFile", "download"),
    ("calendarToday", "calendar"),
    ("call", "phone"),
    ("camera", "screen"),
    ("check", "check"),
    ("close", "chevron"),
    ("delete", "chevron"),
    ("download", "download"),
    ("edit", "record"),
    ("event", "calendar"),
    ("error", "shield"),
    ("fastForward", "chevron"),
    ("favorite", "star"),
    ("favoriteOff", "star"),
    ("folder", "blocks"),
    ("help", "quote"),
    ("home", "arrow-right"),
    ("info", "check"),
    ("locationOn", "map-pin"),
    ("lock", "shield"),
    ("lockOpen", "shield"),
    ("mail", "mail"),
    ("menu", "menu"),
    ("moreVert", "menu"),
    ("moreHoriz", "menu"),
    ("notifications", "star"),
    ("notificationsOff", "star"),
    ("pause", "play"),
    ("payment", "star"),
    ("person", "people"),
    ("phone", "phone"),
    ("photo", "screen"),
    ("play", "play"),
    ("print", "download"),
    ("refresh", "refresh-check"),
    ("rewind", "chevron"),
    ("search", "search"),
    ("send", "arrow-right"),
    ("settings", "gear"),
    ("share", "share-nodes"),
    ("shoppingCart", "download"),
    ("skipNext", "chevron"),
    ("skipPrevious", "chevron"),
    ("star", "star"),
    ("starHalf", "star"),
    ("starOff", "star"),
    ("stop", "play"),
    ("upload", "download"),
    ("visibility", "search"),
    ("visibilityOff", "search"),
    ("volumeDown", "play"),
    ("volumeMute", "play"),
    ("volumeOff", "play"),
    ("volumeUp", "play"),
    ("warning", "shield"),
];

/// The glyph-registry key for a Basic Catalog icon name (by registry key or alias), or `None`.
pub fn icon_key(name: &str) -> Option<&'static str> {
    GLYPHS
        .iter()
        .copied()
        .find(|&(key, _)| key == name)
        .map(|(key, _)| key)
        .or_else(|| {
            ICON_ALIASES
                .iter()
                .copied()
                .find(|&(alias, _)| alias == name)
                .map(|(_, key)| key)
        })
}

/// The text glyph for a known icon name, or `None` when the icon is unknown.
pub fn icon_glyph(name: &str) -> Option<char> {
    let key = icon_key(name)?;
    GLYPHS
        .iter()
        .copied()
        .find(|&(candidate, _)| candidate == key)
        .map(|(_, glyph)| glyph)
}

/// The stated error shown in place of an unknown component name.
pub fn unknown_component_message(name: &str) -> String {
    format!("Unknown A2UI component \"{name}\"")
}

/// The stated error shown in place of a dangling child reference.
pub fn missing_component_message(id: &str) -> String {
    format!("Missing A2UI component \"{id}\"")
}

/// The stated error shown in place of an unknown icon name.
pub fn unknown_icon_message(name: &str) -> String {
    format!("Unknown A2UI icon \"{name}\"")
}

/// The stated refusal shown in place of a disallowed media URL.
pub fn refused_url_message(url: &str) -> String {
    format!(
        "Refused A2UI URL \"{url}\": only http(s):// or root-relative / paths without //, /\\ or whitespace are allowed"
    )
}

/// A DOM-safe id slug derived from a component id (alphanumeric, `-`, `_` only).
///
/// The sanitizer is not injective (`a.b` and `a-b` both become `a-b`); DOM ids that must be
/// unique across a surface are assigned with [`unique_dom_slugs`].
pub fn dom_slug(id: &str) -> String {
    let cleaned: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "component".to_owned()
    } else {
        cleaned
    }
}

/// Assign every component id a unique DOM-safe slug.
///
/// Distinct component ids can sanitize to the same [`dom_slug`] (`a.b` and `a-b` both become
/// `a-b`). Ids are processed in sorted order so the assignment is deterministic: each id takes
/// its sanitized base slug when that is free, otherwise the first free `base-<n>` suffix (`n`
/// starting at 2). Equal ids map to equal slugs and distinct ids never share one.
pub fn unique_dom_slugs<'a>(ids: impl IntoIterator<Item = &'a str>) -> HashMap<String, String> {
    let mut sorted: Vec<&str> = ids.into_iter().collect();
    sorted.sort_unstable();
    sorted.dedup();
    let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut slugs = HashMap::with_capacity(sorted.len());
    for id in sorted {
        let base = dom_slug(id);
        let mut candidate = base.clone();
        let mut suffix = 2usize;
        while !used.insert(candidate.clone()) {
            candidate = format!("{base}-{suffix}");
            suffix += 1;
        }
        slugs.insert(id.to_owned(), candidate);
    }
    slugs
}

/// The HTML form-control name for a bound input: the binding's last path segment (sanitized),
/// falling back to the component id. Mirrors the reference renderers' `fieldName`.
pub fn field_name(component_id: &str, raw_value: Option<&Value>) -> String {
    let from_path = raw_value
        .and_then(bind::binding_path)
        .and_then(|path| path.rsplit('/').next())
        .filter(|segment| !segment.is_empty());
    let raw = from_path.unwrap_or(component_id);
    let mut cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    if cleaned.is_empty() {
        cleaned = "field".to_owned();
    }
    if !cleaned
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
    {
        cleaned = format!("field-{cleaned}");
    }
    cleaned
}

/// Parse a numeric `TextField`'s raw input into a JSON number.
///
/// Integral input that fits `i64` (or `u64`) becomes a JSON integer; other finite decimal or
/// exponent input becomes a JSON float; empty, non-numeric, `NaN` and infinite input return
/// `None`. A numeric field never stores a string, so a `Slider` bound to the same path keeps
/// reading a number through [`bind::resolve_number`].
pub fn parse_numeric_input(raw: &str) -> Option<Value> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(integer) = trimmed.parse::<i64>() {
        return Some(Value::from(integer));
    }
    if let Ok(unsigned) = trimmed.parse::<u64>() {
        return Some(Value::from(unsigned));
    }
    let float = trimmed.parse::<f64>().ok()?;
    if !float.is_finite() {
        return None;
    }
    serde_json::Number::from_f64(float).map(Value::Number)
}

/// Apply a numeric `TextField`'s raw input to `data_model` at the JSON `pointer`.
///
/// Valid input writes a JSON number and returns `true`; invalid input leaves the previous
/// numeric value untouched (never writes a string) and returns `false`.
pub fn apply_numeric_input(data_model: &mut Value, pointer: &str, raw: &str) -> bool {
    let Some(value) = parse_numeric_input(raw) else {
        return false;
    };
    bind::set_path(data_model, pointer, value).is_ok()
}

/// The first component id referenced by `component` (via `child`, `children`, `Tabs.tabs[].child`
/// or `Modal.trigger`/`content`) that is absent from `components`. Used by unit tests and by
/// diagnostics; the renderer reports each missing reference inline as it encounters it.
pub fn first_missing_child(
    component: &Value,
    components: &HashMap<String, Value>,
) -> Option<String> {
    let mut references: Vec<&str> = Vec::new();
    if let Some(child) = component.get("child").and_then(Value::as_str) {
        references.push(child);
    }
    if let Some(children) = component.get("children").and_then(Value::as_array) {
        for child in children {
            if let Some(child) = child.as_str() {
                references.push(child);
            }
        }
    }
    if let Some(tabs) = component.get("tabs").and_then(Value::as_array) {
        for tab in tabs {
            if let Some(child) = tab.get("child").and_then(Value::as_str) {
                references.push(child);
            }
        }
    }
    for field in ["trigger", "content"] {
        if let Some(child) = component.get(field).and_then(Value::as_str) {
            references.push(child);
        }
    }
    references
        .into_iter()
        .find(|child| !components.contains_key(*child))
        .map(str::to_owned)
}

// ── wasm32 renderer ────────────────────────────────────────────────────────────────────────

#[cfg(target_arch = "wasm32")]
use std::sync::Arc;

#[cfg(target_arch = "wasm32")]
use leptos::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

#[cfg(target_arch = "wasm32")]
use crate::surface::SurfaceDocument;
#[cfg(target_arch = "wasm32")]
use crate::surface::actions::{self, SurfaceAction};

#[cfg(target_arch = "wasm32")]
const MAX_DEPTH: usize = 64;

/// Shared render state: the parsed document (components + surface id), the reactive data model
/// signal and the host's action callback. Cheap to clone (`Arc` + `Copy` handles).
#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
struct RenderContext {
    document: Arc<SurfaceDocument>,
    dom_slugs: HashMap<String, String>,
    data_model: RwSignal<Value>,
    on_action: Callback<SurfaceAction>,
}

#[cfg(target_arch = "wasm32")]
impl RenderContext {
    /// The unique DOM slug for a component id, falling back to the plain sanitizer for an id
    /// absent from the document.
    fn slug(&self, id: &str) -> String {
        self.dom_slugs
            .get(id)
            .cloned()
            .unwrap_or_else(|| dom_slug(id))
    }
}

/// Render a parsed surface document to a type-erased Leptos view. Called by
/// `crate::surface::SurfaceView`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn render_surface(
    document: SurfaceDocument,
    on_action: Callback<SurfaceAction>,
) -> AnyView {
    let root_id = document.root_id.clone();
    let data_model = RwSignal::new(document.data_model.clone());
    let dom_slugs = unique_dom_slugs(document.components.keys().map(String::as_str));
    let context = RenderContext {
        document: Arc::new(document),
        dom_slugs,
        data_model,
        on_action,
    };
    render_component(&context, &root_id, &[])
}

#[cfg(target_arch = "wasm32")]
fn error_view(message: String) -> AnyView {
    view! {
        <div class="a2ui-error callout warn" role="alert">
            {message}
        </div>
    }
    .into_any()
}

/// The value of an `<input>` or `<textarea>` event target.
#[cfg(target_arch = "wasm32")]
fn event_value(event: &web_sys::Event) -> String {
    if let Some(value) = event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
    {
        return value;
    }
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        .map(|area| area.value())
        .unwrap_or_default()
}

/// The checked state of a checkbox `<input>` event target.
#[cfg(target_arch = "wasm32")]
fn event_target_checked(event: &web_sys::Event) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.checked())
        .unwrap_or(false)
}

#[cfg(target_arch = "wasm32")]
fn flag(component: &Value, camel: &str, snake: &str) -> bool {
    component
        .get(camel)
        .or_else(|| component.get(snake))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// One input control's binding: reads from the reactive data model when `@path`-bound (or from a
/// literal), and writes changes back to the data model so dependent components re-render. An
/// unbound literal control keeps its edit in a local signal.
#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
struct FieldBinding {
    data_model: RwSignal<Value>,
    binding: Value,
    path: Option<String>,
    local: RwSignal<Option<Value>>,
}

#[cfg(target_arch = "wasm32")]
impl FieldBinding {
    fn new(data_model: RwSignal<Value>, raw: Option<&Value>) -> Self {
        let binding = raw.cloned().unwrap_or(Value::Null);
        let path = bind::binding_path(&binding).map(str::to_owned);
        Self {
            data_model,
            binding,
            path,
            local: RwSignal::new(None),
        }
    }

    fn string(&self) -> String {
        match self.local.get() {
            Some(value) => bind::value_to_string(&value),
            None => {
                let model = self.data_model.get();
                bind::resolve_string(&self.binding, &model)
            }
        }
    }

    fn boolean(&self) -> bool {
        match self.local.get() {
            Some(value) => bind::value_to_bool(&value),
            None => {
                let model = self.data_model.get();
                bind::resolve_bool(&self.binding, &model)
            }
        }
    }

    fn number(&self) -> Option<f64> {
        match self.local.get() {
            Some(value) => bind::value_to_number(&value),
            None => {
                let model = self.data_model.get();
                bind::resolve_number(&self.binding, &model)
            }
        }
    }

    fn string_list(&self) -> Vec<String> {
        match self.local.get() {
            Some(value) => bind::value_to_string_list(&value),
            None => {
                let model = self.data_model.get();
                bind::resolve_string_list(&self.binding, &model)
            }
        }
    }

    fn write(&self, value: Value) {
        match &self.path {
            Some(path) => {
                let path = path.clone();
                self.data_model.update(|model| {
                    let _ = bind::set_path(model, &path, value);
                });
                self.local.set(None);
            }
            None => self.local.set(Some(value)),
        }
    }

    /// Write a numeric `TextField`'s raw input: a valid number is stored as a JSON number;
    /// invalid input leaves the previous value untouched.
    fn write_numeric(&self, raw: &str) -> bool {
        match parse_numeric_input(raw) {
            Some(value) => {
                self.write(value);
                true
            }
            None => false,
        }
    }
}

/// The shared render guard: resolve a component id and refuse a dangling reference, a cycle or
/// nesting beyond [`MAX_DEPTH`]. Used by every path that renders a component by id, including
/// the inline `Text` label path inside a `Button`.
#[cfg(target_arch = "wasm32")]
fn checked_component<'a>(
    context: &'a RenderContext,
    id: &str,
    stack: &[String],
) -> Result<&'a Value, AnyView> {
    let Some(component) = context.document.components.get(id) else {
        return Err(error_view(missing_component_message(id)));
    };
    if stack.iter().any(|seen| seen == id) {
        return Err(error_view(format!("A2UI component cycle through \"{id}\"")));
    }
    if stack.len() >= MAX_DEPTH {
        return Err(error_view(format!(
            "A2UI component nesting is too deep at \"{id}\""
        )));
    }
    Ok(component)
}

#[cfg(target_arch = "wasm32")]
fn render_component(context: &RenderContext, id: &str, stack: &[String]) -> AnyView {
    let component = match checked_component(context, id, stack) {
        Ok(component) => component,
        Err(error) => return error,
    };
    let name = component
        .get("component")
        .and_then(Value::as_str)
        .unwrap_or("<missing>");
    let mut next_stack = Vec::with_capacity(stack.len() + 1);
    next_stack.extend_from_slice(stack);
    next_stack.push(id.to_owned());
    match name {
        "Row" => render_row(context, component, &next_stack),
        "Column" => render_column(context, component, &next_stack),
        "List" => render_list(context, component, &next_stack),
        "Card" => render_card(context, id, component, &next_stack),
        "Tabs" => render_tabs(context, id, component, &next_stack),
        "Modal" => render_modal(context, id, component, &next_stack),
        "Divider" => render_divider(component),
        "Text" => render_text(context, component),
        "Image" => render_image(context, component),
        "Icon" => render_icon(context, component),
        "Video" => render_video(context, component),
        "AudioPlayer" => render_audio_player(context, component),
        "Button" => render_button(context, id, component, &next_stack),
        "TextField" => render_text_field(context, id, component),
        "CheckBox" => render_check_box(context, id, component),
        "ChoicePicker" => render_choice_picker(context, id, component),
        "Slider" => render_slider(context, id, component),
        "DateTimeInput" => render_date_time_input(context, id, component),
        _ => error_view(unknown_component_message(name)),
    }
}

#[cfg(target_arch = "wasm32")]
fn render_children(context: &RenderContext, component: &Value, stack: &[String]) -> Vec<AnyView> {
    let Some(children) = component.get("children").and_then(Value::as_array) else {
        return Vec::new();
    };
    children
        .iter()
        .map(|child| match child.as_str() {
            Some(child_id) => render_component(context, child_id, stack),
            None => error_view("A2UI child must be a component id".to_owned()),
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
fn render_row(context: &RenderContext, component: &Value, stack: &[String]) -> AnyView {
    let children = render_children(context, component, stack);
    let class = with_extension_class(component, "a2ui-row");
    view! {
        <div class=class>
            {children.into_iter().collect_view()}
        </div>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_column(context: &RenderContext, component: &Value, stack: &[String]) -> AnyView {
    let children = render_children(context, component, stack);
    let class = with_extension_class(component, "a2ui-col");
    view! {
        <div class=class>
            {children.into_iter().collect_view()}
        </div>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_list(context: &RenderContext, component: &Value, stack: &[String]) -> AnyView {
    let direction = match component.get("direction").and_then(Value::as_str) {
        Some("horizontal") => "horizontal",
        _ => "vertical",
    };
    let base = format!("a2ui-list a2ui-list-{direction}");
    let class = with_extension_class(component, &base);
    let children = render_children(context, component, stack);
    view! {
        <div class=class role="list">
            {children.into_iter().collect_view()}
        </div>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_card(context: &RenderContext, id: &str, component: &Value, stack: &[String]) -> AnyView {
    let Some(child_id) = component.get("child").and_then(Value::as_str) else {
        return error_view(format!(
            "A2UI Card \"{id}\" is missing its child component id"
        ));
    };
    let child = render_component(context, child_id, stack);
    let class = with_extension_class(component, "a2ui-card");
    view! {
        <article class=class>{child}</article>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_tabs(context: &RenderContext, id: &str, component: &Value, stack: &[String]) -> AnyView {
    let Some(tabs) = component.get("tabs").and_then(Value::as_array) else {
        return error_view(format!("A2UI Tabs \"{id}\" requires a tabs list"));
    };
    let selected = RwSignal::new(0usize);
    let class = with_extension_class(component, "a2ui-tabs");
    let slug = context.slug(id);
    let data_model = context.data_model;
    let mut buttons: Vec<AnyView> = Vec::with_capacity(tabs.len());
    let mut panels: Vec<AnyView> = Vec::with_capacity(tabs.len());
    for (index, tab) in tabs.iter().enumerate() {
        let title_binding = tab.get("title").cloned().unwrap_or(Value::Null);
        let button_id = format!("{slug}-tab-{index}");
        let panel_id = format!("{slug}-panel-{index}");
        let button_id_for_panel = button_id.clone();
        let panel_id_for_button = panel_id.clone();
        buttons.push(
            view! {
                <button
                    type="button"
                    class="a2ui-tab"
                    role="tab"
                    id=button_id
                    aria-controls=panel_id_for_button
                    aria-selected=move || (selected.get() == index).to_string()
                    on:click=move |_event: web_sys::MouseEvent| selected.set(index)
                >
                    {move || {
                        let model = data_model.get();
                        bind::resolve_string(&title_binding, &model)
                    }}
                </button>
            }
            .into_any(),
        );
        let body = match tab.get("child").and_then(Value::as_str) {
            Some(child_id) => render_component(context, child_id, stack),
            None => error_view(format!(
                "A2UI Tabs \"{id}\" tab {index} is missing its child component id"
            )),
        };
        panels.push(
            view! {
                <div
                    class="a2ui-tab-panel"
                    role="tabpanel"
                    id=panel_id
                    aria-labelledby=button_id_for_panel
                    hidden=move || selected.get() != index
                >
                    {body}
                </div>
            }
            .into_any(),
        );
    }
    view! {
        <div class=class>
            <div class="a2ui-tablist" role="tablist">
                {buttons.into_iter().collect_view()}
            </div>
            {panels.into_iter().collect_view()}
        </div>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_modal(context: &RenderContext, id: &str, component: &Value, stack: &[String]) -> AnyView {
    let Some(trigger_id) = component.get("trigger").and_then(Value::as_str) else {
        return error_view(format!(
            "A2UI Modal \"{id}\" is missing its trigger component id"
        ));
    };
    let Some(content_id) = component.get("content").and_then(Value::as_str) else {
        return error_view(format!(
            "A2UI Modal \"{id}\" is missing its content component id"
        ));
    };
    let open = RwSignal::new(false);
    let trigger_ref = NodeRef::<leptos::html::Div>::new();
    let trigger = render_component(context, trigger_id, stack);
    let content = render_component(context, content_id, stack);
    let class = with_extension_class(component, "a2ui-modal");
    let dialog_id = format!("a2ui-modal-dialog-{}", context.slug(id));
    let dialog_id_for_trigger = dialog_id.clone();
    view! {
        <div class=class>
            <div
                class="a2ui-modal-trigger"
                role="button"
                tabindex="0"
                node_ref=trigger_ref
                aria-expanded=move || open.get().to_string()
                aria-controls=dialog_id_for_trigger
                on:click=move |_event: web_sys::MouseEvent| {
                    open.update(|value| *value = !*value);
                }
                on:keydown=move |event: web_sys::KeyboardEvent| {
                    // Only keydowns on the trigger itself toggle or close the modal: a bubbled
                    // keydown from a descendant (the trigger's own content) is ignored.
                    let Some(trigger) = trigger_ref.get() else {
                        return;
                    };
                    let trigger_node: &web_sys::Node = trigger.unchecked_ref();
                    let target_is_trigger = event
                        .target()
                        .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                        .is_some_and(|target| trigger_node.is_same_node(Some(&target)));
                    if !target_is_trigger {
                        return;
                    }
                    match event.key().as_str() {
                        "Enter" | " " | "Spacebar" => {
                            event.prevent_default();
                            open.update(|value| *value = !*value);
                        }
                        "Escape" | "Esc" => {
                            event.prevent_default();
                            open.set(false);
                        }
                        _ => {}
                    }
                }
            >
                {trigger}
            </div>
            <div
                id=dialog_id
                class="a2ui-modal-content"
                role="dialog"
                hidden=move || !open.get()
            >
                {content}
            </div>
        </div>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_divider(component: &Value) -> AnyView {
    if component.get("axis").and_then(Value::as_str) == Some("vertical") {
        let class = with_extension_class(component, "a2ui-divider a2ui-divider-vertical");
        view! {
            <div class=class role="separator" aria-orientation="vertical"></div>
        }
        .into_any()
    } else {
        let class = with_extension_class(component, "a2ui-divider");
        view! { <hr class=class/> }.into_any()
    }
}

#[cfg(target_arch = "wasm32")]
fn text_class(component: &Value) -> String {
    let variant = component
        .get("variant")
        .and_then(Value::as_str)
        .unwrap_or("body");
    let mut base = String::from("a2ui-text");
    if let Some(token) = class_token(variant) {
        base.push_str(&format!(" a2ui-{token}"));
    }
    with_extension_class(component, &base)
}

#[cfg(target_arch = "wasm32")]
fn render_text(context: &RenderContext, component: &Value) -> AnyView {
    let binding = component.get("text").cloned().unwrap_or(Value::Null);
    let class = text_class(component);
    let data_model = context.data_model;
    view! {
        <p class=class>
            {move || {
                let model = data_model.get();
                bind::resolve_string(&binding, &model)
            }}
        </p>
    }
    .into_any()
}

/// A `Text` rendered as phrasing content (`<span>`), for use inside a `Button` where a `<p>`
/// would violate the button's phrasing-content model. Classes and `@path` binding match
/// [`render_text`].
#[cfg(target_arch = "wasm32")]
fn render_text_inline(context: &RenderContext, component: &Value) -> AnyView {
    let binding = component.get("text").cloned().unwrap_or(Value::Null);
    let class = text_class(component);
    let data_model = context.data_model;
    view! {
        <span class=class>
            {move || {
                let model = data_model.get();
                bind::resolve_string(&binding, &model)
            }}
        </span>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_image(context: &RenderContext, component: &Value) -> AnyView {
    let url_binding = component.get("url").cloned().unwrap_or(Value::Null);
    let description_binding = component.get("description").cloned().unwrap_or(Value::Null);
    let variant = component.get("variant").and_then(Value::as_str);
    let mut base = String::from("a2ui-image");
    if let Some(token) = variant.and_then(class_token) {
        base.push_str(&format!(" a2ui-{token}"));
    } else {
        base.push_str(" a2ui-mediumfeature");
    }
    let class = with_extension_class(component, &base);
    let data_model = context.data_model;
    view! {
        {move || {
            let model = data_model.get();
            let url = bind::resolve_string(&url_binding, &model);
            if !url_is_allowed(&url) {
                return error_view(refused_url_message(&url));
            }
            let description = description_binding.clone();
            let class_value = class.clone();
            view! {
                <img
                    class=class_value
                    src=url
                    alt=move || {
                        let model = data_model.get();
                        bind::resolve_string(&description, &model)
                    }
                    loading="lazy"
                    decoding="async"
                />
            }
            .into_any()
        }}
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_icon(context: &RenderContext, component: &Value) -> AnyView {
    let name_binding = component.get("name").cloned().unwrap_or(Value::Null);
    let class = with_extension_class(component, "a2ui-icon ic");
    let data_model = context.data_model;
    view! {
        {move || {
            let model = data_model.get();
            let name = bind::resolve_string(&name_binding, &model);
            match icon_glyph(&name) {
                Some(glyph) => {
                    let class_value = class.clone();
                    let label = name.clone();
                    view! {
                        <span class=class_value role="img" aria-label=label>
                            {glyph.to_string()}
                        </span>
                    }
                    .into_any()
                }
                None => error_view(unknown_icon_message(&name)),
            }
        }}
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_video(context: &RenderContext, component: &Value) -> AnyView {
    let url_binding = component.get("url").cloned().unwrap_or(Value::Null);
    let description_binding = component.get("description").cloned().unwrap_or(Value::Null);
    let poster_binding = component
        .get("posterUrl")
        .or_else(|| component.get("poster"))
        .cloned()
        .unwrap_or(Value::Null);
    let class = with_extension_class(component, "a2ui-video");
    let data_model = context.data_model;
    view! {
        {move || {
            let model = data_model.get();
            let url = bind::resolve_string(&url_binding, &model);
            if !url_is_allowed(&url) {
                return error_view(refused_url_message(&url));
            }
            let description = bind::resolve_string(&description_binding, &model);
            let poster_raw = bind::resolve_string(&poster_binding, &model);
            let poster = if poster_raw.is_empty() {
                None
            } else if url_is_allowed(&poster_raw) {
                Some(poster_raw)
            } else {
                return error_view(refused_url_message(&poster_raw));
            };
            let class_value = class.clone();
            view! {
                <video
                    class=class_value
                    src=url
                    poster=poster
                    controls
                    preload="metadata"
                    aria-label=description
                ></video>
            }
            .into_any()
        }}
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_audio_player(context: &RenderContext, component: &Value) -> AnyView {
    let url_binding = component.get("url").cloned().unwrap_or(Value::Null);
    let description_binding = component.get("description").cloned().unwrap_or(Value::Null);
    let class = with_extension_class(component, "a2ui-audio");
    let data_model = context.data_model;
    view! {
        {move || {
            let model = data_model.get();
            let url = bind::resolve_string(&url_binding, &model);
            if !url_is_allowed(&url) {
                return error_view(refused_url_message(&url));
            }
            let description = bind::resolve_string(&description_binding, &model);
            let class_value = class.clone();
            view! {
                <audio
                    class=class_value
                    src=url
                    controls
                    preload="metadata"
                    aria-label=description
                ></audio>
            }
            .into_any()
        }}
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_button(
    context: &RenderContext,
    id: &str,
    component: &Value,
    stack: &[String],
) -> AnyView {
    let Some(child_id) = component.get("child").and_then(Value::as_str) else {
        return error_view(format!(
            "A2UI Button \"{id}\" is missing its child component id"
        ));
    };
    // A Text label renders as phrasing content (`<span>`) so the button never contains a `<p>`;
    // any other child renders through the normal catalog path. The inline branch resolves its
    // child through the same cycle/depth guard as `render_component`.
    let child = match checked_component(context, child_id, stack) {
        Err(error) => error,
        Ok(child_component)
            if child_component.get("component").and_then(Value::as_str) == Some("Text") =>
        {
            render_text_inline(context, child_component)
        }
        Ok(_) => render_component(context, child_id, stack),
    };
    let enabled = actions::event_name(component).is_some();
    let variant = component
        .get("variant")
        .and_then(Value::as_str)
        .unwrap_or("default");
    let mut base = String::from("a2ui-button btn");
    match class_token(variant) {
        Some(token) => base.push_str(&format!(" a2ui-button-{token}")),
        None => base.push_str(" a2ui-button-default"),
    }
    let class = with_extension_class(component, &base);
    let component_for_click = component.clone();
    let component_id = id.to_owned();
    let surface_id = context.document.surface_id.clone();
    let data_model = context.data_model;
    let on_action = context.on_action;
    let on_click = move |_event: web_sys::MouseEvent| {
        let model = data_model.get_untracked();
        if let Ok(action) =
            actions::build_action(&surface_id, &component_id, &component_for_click, &model)
        {
            on_action.run(action);
        }
    };
    view! {
        <button type="button" class=class disabled=!enabled on:click=on_click>
            {child}
        </button>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_text_field(context: &RenderContext, id: &str, component: &Value) -> AnyView {
    let data_model = context.data_model;
    let field = FieldBinding::new(data_model, component.get("value"));
    let label_binding = component.get("label").cloned().unwrap_or(Value::Null);
    let variant = component
        .get("variant")
        .and_then(Value::as_str)
        .unwrap_or("shortText");
    let class = with_extension_class(component, "a2ui-field a2ui-textfield");
    let field_id = format!("a2ui-field-{}", context.slug(id));
    let placeholder_binding = component.get("placeholder").cloned().unwrap_or(Value::Null);
    let field_read = field.clone();
    let field_write = field.clone();
    let placeholder_id = field_id.clone();
    let control = match variant {
        "longText" | "multiline" => {
            let placeholder_read = placeholder_binding.clone();
            let field_read = field_read.clone();
            let field_write = field_write.clone();
            view! {
                <textarea
                    id=placeholder_id
                    class="a2ui-input"
                    prop:value=move || field_read.string()
                    placeholder=move || {
                        let model = data_model.get();
                        bind::resolve_string(&placeholder_read, &model)
                    }
                    on:input=move |event| {
                        field_write.write(Value::String(event_value(&event)));
                    }
                ></textarea>
            }
            .into_any()
        }
        "number" => {
            let placeholder_read = placeholder_binding.clone();
            let input_id = field_id.clone();
            let field_read_number = field_read.clone();
            let field_write_number = field_write.clone();
            view! {
                <input
                    id=input_id
                    class="a2ui-input"
                    type="number"
                    prop:value=move || field_read_number.string()
                    placeholder=move || {
                        let model = data_model.get();
                        bind::resolve_string(&placeholder_read, &model)
                    }
                    on:input=move |event| {
                        field_write_number.write_numeric(&event_value(&event));
                    }
                />
            }
            .into_any()
        }
        "obscured" => {
            let placeholder_read = placeholder_binding.clone();
            let input_id = field_id.clone();
            let field_read_password = field_read.clone();
            let field_write_password = field_write.clone();
            view! {
                <input
                    id=input_id
                    class="a2ui-input"
                    type="password"
                    prop:value=move || field_read_password.string()
                    placeholder=move || {
                        let model = data_model.get();
                        bind::resolve_string(&placeholder_read, &model)
                    }
                    on:input=move |event| {
                        field_write_password.write(Value::String(event_value(&event)));
                    }
                />
            }
            .into_any()
        }
        _ => {
            let placeholder_read = placeholder_binding.clone();
            let input_id = field_id.clone();
            let field_read = field_read.clone();
            let field_write = field_write.clone();
            view! {
                <input
                    id=input_id
                    class="a2ui-input"
                    type="text"
                    prop:value=move || field_read.string()
                    placeholder=move || {
                        let model = data_model.get();
                        bind::resolve_string(&placeholder_read, &model)
                    }
                    on:input=move |event| {
                        field_write.write(Value::String(event_value(&event)));
                    }
                />
            }
            .into_any()
        }
    };
    let label_for = field_id;
    view! {
        <label class=class for=label_for>
            <span class="a2ui-field-label">
                {move || {
                    let model = data_model.get();
                    bind::resolve_string(&label_binding, &model)
                }}
            </span>
            {control}
        </label>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_check_box(context: &RenderContext, id: &str, component: &Value) -> AnyView {
    let data_model = context.data_model;
    let field = FieldBinding::new(data_model, component.get("value"));
    let label_binding = component.get("label").cloned().unwrap_or(Value::Null);
    let field_read = field.clone();
    let field_write = field;
    let class = with_extension_class(component, "a2ui-field a2ui-checkbox");
    let field_id = format!("a2ui-field-{}", context.slug(id));
    let input_id = field_id.clone();
    let name = field_name(id, component.get("value"));
    view! {
        <label class=class for=field_id>
            <input
                type="checkbox"
                id=input_id
                name=name
                prop:checked=move || field_read.boolean()
                on:change=move |event| {
                    field_write.write(Value::Bool(event_target_checked(&event)));
                }
            />
            <span class="a2ui-field-label">
                {move || {
                    let model = data_model.get();
                    bind::resolve_string(&label_binding, &model)
                }}
            </span>
        </label>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_choice_picker(context: &RenderContext, id: &str, component: &Value) -> AnyView {
    let Some(options) = component.get("options").and_then(Value::as_array) else {
        return error_view(format!(
            "A2UI ChoicePicker \"{id}\" requires an options list"
        ));
    };
    let data_model = context.data_model;
    let field = FieldBinding::new(data_model, component.get("value"));
    let label_binding = component.get("label").cloned().unwrap_or(Value::Null);
    let variant = component
        .get("variant")
        .and_then(Value::as_str)
        .unwrap_or("mutuallyExclusive");
    let mutually_exclusive = variant != "multipleSelection";
    let display = component
        .get("displayStyle")
        .and_then(Value::as_str)
        .unwrap_or("checkbox");
    let display_token = class_token(display).unwrap_or_else(|| "checkbox".to_owned());
    let variant_class = if mutually_exclusive {
        "a2ui-choice-single"
    } else {
        "a2ui-choice-multiple"
    };
    let base = format!("a2ui-field a2ui-choice a2ui-choice-{display_token} {variant_class}");
    let class = with_extension_class(component, &base);
    let input_type = if mutually_exclusive {
        "radio"
    } else {
        "checkbox"
    };
    let name = field_name(id, component.get("value"));
    let rows: Vec<AnyView> = options
        .iter()
        .map(|option| {
            let option_label = option.get("label").cloned().unwrap_or(Value::Null);
            let option_value = option
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let field_read = field.clone();
            let field_write = field.clone();
            let value_for_check = option_value.clone();
            let value_for_event = option_value.clone();
            let name_value = name.clone();
            let input_value = option_value;
            view! {
                <label class="a2ui-choice-option">
                    <input
                        type=input_type
                        name=name_value
                        value=input_value
                        prop:checked=move || {
                            field_read
                                .string_list()
                                .iter()
                                .any(|item| item == &value_for_check)
                        }
                        on:change=move |event| {
                            let checked = event_target_checked(&event);
                            let mut selected = field_write.string_list();
                            if mutually_exclusive {
                                if checked {
                                    selected = vec![value_for_event.clone()];
                                }
                            } else if checked {
                                if !selected.iter().any(|item| item == &value_for_event) {
                                    selected.push(value_for_event.clone());
                                }
                            } else {
                                selected.retain(|item| item != &value_for_event);
                            }
                            field_write.write(Value::Array(
                                selected.into_iter().map(Value::from).collect(),
                            ));
                        }
                    />
                    <span>
                        {move || {
                            let model = data_model.get();
                            bind::resolve_string(&option_label, &model)
                        }}
                    </span>
                </label>
            }
            .into_any()
        })
        .collect();
    view! {
        <fieldset class=class>
            <legend class="a2ui-field-label">
                {move || {
                    let model = data_model.get();
                    bind::resolve_string(&label_binding, &model)
                }}
            </legend>
            {rows.into_iter().collect_view()}
        </fieldset>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_slider(context: &RenderContext, id: &str, component: &Value) -> AnyView {
    let data_model = context.data_model;
    let field = FieldBinding::new(data_model, component.get("value"));
    let label_binding = component.get("label").cloned().unwrap_or(Value::Null);
    let min = component.get("min").and_then(Value::as_f64).unwrap_or(0.0);
    let max = component
        .get("max")
        .and_then(Value::as_f64)
        .unwrap_or(100.0);
    let step = component
        .get("steps")
        .and_then(Value::as_f64)
        .filter(|value| *value > 0.0);
    let field_read = field.clone();
    let field_write = field;
    let class = with_extension_class(component, "a2ui-field a2ui-slider");
    let field_id = format!("a2ui-field-{}", context.slug(id));
    let input_id = field_id.clone();
    let name = field_name(id, component.get("value"));
    let min_attr = min.to_string();
    let max_attr = max.to_string();
    let step_attr = step.map(|value| value.to_string());
    view! {
        <label class=class for=field_id>
            <span class="a2ui-field-label">
                {move || {
                    let model = data_model.get();
                    bind::resolve_string(&label_binding, &model)
                }}
            </span>
            <input
                type="range"
                id=input_id
                name=name
                min=min_attr
                max=max_attr
                step=step_attr
                prop:value=move || field_read.number().unwrap_or(min).to_string()
                on:input=move |event| {
                    if let Ok(value) = event_value(&event).parse::<f64>()
                        && value.is_finite()
                    {
                        field_write.write(Value::from(value));
                    }
                }
            />
        </label>
    }
    .into_any()
}

#[cfg(target_arch = "wasm32")]
fn render_date_time_input(context: &RenderContext, id: &str, component: &Value) -> AnyView {
    let data_model = context.data_model;
    let field = FieldBinding::new(data_model, component.get("value"));
    let label_binding = component.get("label").cloned().unwrap_or(Value::Null);
    let enable_date = flag(component, "enableDate", "enable_date");
    let enable_time = flag(component, "enableTime", "enable_time");
    let input_type = if enable_date && enable_time {
        "datetime-local"
    } else if enable_time {
        "time"
    } else {
        "date"
    };
    let min_binding = component.get("min").cloned();
    let max_binding = component.get("max").cloned();
    let field_read = field.clone();
    let field_write = field;
    let class = with_extension_class(component, "a2ui-field a2ui-datetime");
    let field_id = format!("a2ui-field-{}", context.slug(id));
    let input_id = field_id.clone();
    let name = field_name(id, component.get("value"));
    let min_attr = move || {
        min_binding.as_ref().map(|binding| {
            let model = data_model.get();
            bind::resolve_string(binding, &model)
        })
    };
    let max_attr = move || {
        max_binding.as_ref().map(|binding| {
            let model = data_model.get();
            bind::resolve_string(binding, &model)
        })
    };
    view! {
        <label class=class for=field_id>
            <span class="a2ui-field-label">
                {move || {
                    let model = data_model.get();
                    bind::resolve_string(&label_binding, &model)
                }}
            </span>
            <input
                type=input_type
                id=input_id
                name=name
                min=min_attr
                max=max_attr
                prop:value=move || field_read.string()
                on:input=move |event| {
                    field_write.write(Value::String(event_value(&event)));
                }
            />
        </label>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn catalog_lists_the_eighteen_basic_components() {
        assert_eq!(COMPONENT_NAMES.len(), 18);
        assert!(is_component_name("DateTimeInput"));
        assert!(!is_component_name("Sparkline"));
        for name in COMPONENT_NAMES {
            assert!(is_component_name(name), "{name} must be in the catalog");
        }
    }

    #[test]
    fn url_allowlist_matches_the_validator() {
        assert!(url_is_allowed("https://example.com/a.png"));
        assert!(url_is_allowed("http://example.com/a.png"));
        assert!(url_is_allowed("/assets/logo.png"));
        assert!(url_is_allowed("/projects/1"));
        assert!(!url_is_allowed("//evil.example"));
        assert!(!url_is_allowed("//evil.example/a.png"));
        assert!(!url_is_allowed("/\\evil.example/x"));
        assert!(!url_is_allowed("javascript:alert(1)"));
        assert!(!url_is_allowed("data:text/html,boom"));
        assert!(!url_is_allowed("relative/path.png"));
        assert!(!url_is_allowed(""));
        assert!(!url_is_allowed("https://example.com/a b.png"));
        assert!(!url_is_allowed("https://example.com/a\n.png"));
        assert!(!url_is_allowed(" /projects/1"));
        assert!(!url_is_allowed("/projects/1\t"));
        assert!(!url_is_allowed("/projects/\u{0}1"));
        assert_eq!(
            refused_url_message("javascript:alert(1)"),
            "Refused A2UI URL \"javascript:alert(1)\": only http(s):// or root-relative / paths without //, /\\ or whitespace are allowed"
        );
    }

    #[test]
    fn stated_error_messages_name_the_offender() {
        assert_eq!(
            unknown_component_message("Sparkline"),
            "Unknown A2UI component \"Sparkline\""
        );
        assert_eq!(
            missing_component_message("ghost"),
            "Missing A2UI component \"ghost\""
        );
        assert_eq!(unknown_icon_message("bogus"), "Unknown A2UI icon \"bogus\"");
    }

    #[test]
    fn icon_registry_resolves_aliases_and_rejects_unknown_names() {
        assert_eq!(icon_key("check"), Some("check"));
        assert_eq!(icon_key("arrowForward"), Some("arrow-right"));
        assert_eq!(icon_key("accountCircle"), Some("people"));
        assert_eq!(icon_key("bogus"), None);
        assert!(icon_glyph("check").is_some());
        assert!(icon_glyph("arrowForward").is_some());
        assert!(icon_glyph("warning").is_some());
        assert_eq!(icon_glyph("bogus"), None);
        for &(alias, key) in ICON_ALIASES {
            assert!(icon_glyph(alias).is_some(), "alias {alias} must resolve");
            assert!(
                GLYPHS.iter().any(|(candidate, _)| candidate == &key),
                "alias {alias} targets a missing glyph key {key}"
            );
        }
    }

    #[test]
    fn class_allowlist_and_tokens_reject_injection() {
        assert!(class_is_allowed("a2ui-card"));
        assert!(class_is_allowed("a2ui-button primary"));
        assert!(class_is_allowed("tone_warm-2"));
        assert!(!class_is_allowed(""));
        assert!(!class_is_allowed("Upper"));
        assert!(!class_is_allowed("1leading"));
        assert!(!class_is_allowed(" spaced"));
        assert!(!class_is_allowed("trailing "));
        assert!(!class_is_allowed("bad{class}"));
        assert!(!class_is_allowed("on\"click"));
        let too_long = "a".repeat(81);
        assert!(!class_is_allowed(&too_long));

        assert_eq!(class_token("body"), Some("body".to_owned()));
        assert_eq!(
            class_token("mediumFeature"),
            Some("mediumfeature".to_owned())
        );
        assert_eq!(class_token("x y"), None);
        assert_eq!(class_token("bad!"), None);
        assert_eq!(class_token(""), None);
        assert_eq!(class_token("1x"), None);
    }

    #[test]
    fn extension_class_is_applied_only_when_allowed() {
        let allowed = json!({"@metadata": {"extensions": {"html": {"class": "accent"}}}});
        assert_eq!(extension_class(&allowed), Some("accent"));
        assert_eq!(
            with_extension_class(&allowed, "a2ui-card"),
            "a2ui-card accent"
        );
        let refused = json!({"@metadata": {"extensions": {"html": {"class": "Bad!"}}}});
        assert_eq!(extension_class(&refused), None);
        assert_eq!(with_extension_class(&refused, "a2ui-card"), "a2ui-card");
        assert_eq!(with_extension_class(&json!({}), "a2ui-card"), "a2ui-card");
    }

    #[test]
    fn first_missing_child_finds_dangling_references() {
        let components: HashMap<String, Value> = [
            ("root".to_owned(), json!({"id": "root"})),
            ("tabs".to_owned(), json!({"id": "tabs"})),
            ("trigger".to_owned(), json!({"id": "trigger"})),
            ("content".to_owned(), json!({"id": "content"})),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            first_missing_child(&json!({"child": "root"}), &components),
            None
        );
        assert_eq!(
            first_missing_child(&json!({"children": ["root", "ghost"]}), &components),
            Some("ghost".to_owned())
        );
        assert_eq!(
            first_missing_child(
                &json!({"tabs": [{"title": "A", "child": "root"}, {"child": "missing-tab"}]}),
                &components
            ),
            Some("missing-tab".to_owned())
        );
        assert_eq!(
            first_missing_child(
                &json!({"trigger": "trigger", "content": "missing-content"}),
                &components
            ),
            Some("missing-content".to_owned())
        );
    }

    #[test]
    fn field_names_and_dom_slugs_are_sanitized() {
        assert_eq!(dom_slug("row-1"), "row-1");
        assert_eq!(dom_slug("a b/c"), "a-b-c");
        assert_eq!(dom_slug(""), "component");
        assert_eq!(
            field_name("output-0", Some(&json!({"@path": "/outputs/0/selected"}))),
            "selected"
        );
        assert_eq!(
            field_name("output-0", Some(&json!({"@path": "/outputs/0/name"}))),
            "name"
        );
        assert_eq!(field_name("submit", None), "submit");
        assert_eq!(
            field_name("node-1", Some(&json!({"@path": "/1bad"}))),
            "field-1bad"
        );
        assert_eq!(field_name("node-1", Some(&json!({"@path": "/a b"}))), "a-b");
    }

    #[test]
    fn distinct_component_ids_get_distinct_dom_slugs() {
        let ids = ["", "a", "a b", "a-2", "a-b", "a.b", "a_b"];
        let slugs = unique_dom_slugs(ids);
        assert_eq!(slugs.len(), ids.len());
        assert_eq!(slugs[""], "component");
        assert_eq!(slugs["a"], "a");
        assert_eq!(slugs["a b"], "a-b");
        assert_eq!(slugs["a-2"], "a-2");
        // `a-b` keeps its slug; the ids that sanitize onto it take deterministic suffixes.
        assert_eq!(slugs["a-b"], "a-b-2");
        assert_eq!(slugs["a.b"], "a-b-3");
        assert_eq!(slugs["a_b"], "a_b");
        assert_ne!(slugs["a-b"], slugs["a.b"]);
        let distinct: std::collections::HashSet<&String> = slugs.values().collect();
        assert_eq!(distinct.len(), ids.len());
        // Deterministic regardless of the input order, and duplicate ids collapse to one slug.
        let reversed: Vec<&str> = ids.iter().rev().copied().collect();
        assert_eq!(unique_dom_slugs(reversed), slugs);
        assert_eq!(unique_dom_slugs(["a.b", "a.b"]).len(), 1);
    }

    #[test]
    fn numeric_text_field_write_back_feeds_a_slider_binding() {
        assert_eq!(parse_numeric_input("42"), Some(json!(42)));
        assert_eq!(parse_numeric_input(" -7 "), Some(json!(-7)));
        assert_eq!(parse_numeric_input("3.5"), Some(json!(3.5)));
        assert_eq!(parse_numeric_input("1e3"), Some(json!(1000.0)));
        assert_eq!(parse_numeric_input(""), None);
        assert_eq!(parse_numeric_input("   "), None);
        assert_eq!(parse_numeric_input("abc"), None);
        assert_eq!(parse_numeric_input("12abc"), None);
        assert_eq!(parse_numeric_input("NaN"), None);
        assert_eq!(parse_numeric_input("inf"), None);
        assert_eq!(parse_numeric_input("infinity"), None);

        // A Slider bound to the same path reads the number the numeric TextField writes.
        let slider_value = json!({"@path": "/amount"});
        let mut model = json!({"amount": 5});
        assert!(apply_numeric_input(&mut model, "/amount", "42"));
        assert_eq!(model["amount"], json!(42));
        assert!(!model["amount"].is_string());
        assert_eq!(bind::resolve_number(&slider_value, &model), Some(42.0));

        assert!(apply_numeric_input(&mut model, "/amount", "2.5"));
        assert_eq!(model["amount"], json!(2.5));
        assert_eq!(bind::resolve_number(&slider_value, &model), Some(2.5));

        // Invalid input keeps the previous numeric value and never writes a string.
        assert!(!apply_numeric_input(&mut model, "/amount", "not a number"));
        assert!(!apply_numeric_input(&mut model, "/amount", ""));
        assert_eq!(model["amount"], json!(2.5));
        assert_eq!(bind::resolve_number(&slider_value, &model), Some(2.5));
        assert!(!model["amount"].is_string());
    }
}
