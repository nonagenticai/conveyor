//! The read-only UI status surface the e2e spec drives (`window.__walkGame.ui()`).
//!
//! It publishes the frame's UI facts: the focused control's key, the open modal, the live widget
//! families (read from the marker components on spawned entities, never from a plan), every text
//! field's value, the toast queue, zoom and contrast, the palette/directory/lab state, and each
//! keyed node's rectangle in logical pixels so the spec can click the real controls. Nothing here
//! reads input or changes UI state.

use std::cell::RefCell;
use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui::UiScale;
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::shell::directory::DirectoryState;
use crate::shell::hud::HudRoot;
use crate::shell::lab::LabState;
use crate::shell::palette::{PaletteEntries, PaletteState};
use crate::ui::form::refusal_text;
use crate::ui::render::focus::{FocusSnapshot, UiKey};
use crate::ui::render::style;
use crate::ui::render::widgets::form::Forms;
use crate::ui::render::widgets::modal::ModalStack;
use crate::ui::render::widgets::toast::{ToastKind, Toasts};
use crate::ui::render::widgets::{
    DirectoryMarker, FormMarker, HudMarker, InputMarker, LabMarker, ListMarker, ModalMarker,
    PaletteMarker, PanelMarker, ScrollMarker, TableMarker, TabsMarker, ToastMarker,
};
use crate::ui::render::{UI_API_VERSION, UiConfig};
use crate::world::{ActiveFloor, BuildingData};

thread_local! {
    static UI_STATE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The latest UI snapshot, as JSON (`{}` before the first published frame).
#[wasm_bindgen]
pub fn ui_json() -> String {
    UI_STATE.with(|state| {
        let value = state.borrow();
        if value.is_empty() {
            "{}".to_string()
        } else {
            value.clone()
        }
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ToastRow {
    kind: &'static str,
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LabSnapshot {
    tab: Option<&'static str>,
    list: Option<usize>,
    table: Option<usize>,
    submitted: Option<serde_json::Value>,
    refusal: Option<String>,
    attempts: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PaletteSnapshot {
    open: bool,
    query: String,
    active: usize,
    results: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DirectorySnapshot {
    open: bool,
    floor: u32,
    rooms: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    frame: u64,
    version: u32,
    focus: Option<String>,
    focus_visible: bool,
    modal: Option<&'static str>,
    widgets: Vec<&'static str>,
    values: BTreeMap<String, String>,
    toasts: Vec<ToastRow>,
    zoom: f32,
    contrast: &'static str,
    hud_background: String,
    floor: u32,
    lab: LabSnapshot,
    palette: PaletteSnapshot,
    directory: DirectorySnapshot,
    nodes: BTreeMap<String, [f32; 4]>,
    scrolls: BTreeMap<String, f32>,
}

fn kind_code(kind: ToastKind) -> &'static str {
    match kind {
        ToastKind::Info => "info",
        ToastKind::Success => "success",
        ToastKind::Refusal => "refusal",
    }
}

/// Publishes the UI snapshot each frame, after the UI layout has been computed.
#[allow(clippy::too_many_arguments)]
pub(crate) fn publish(
    focus: Res<FocusSnapshot>,
    config: Res<UiConfig>,
    scale: Res<UiScale>,
    stack: Res<ModalStack>,
    toasts: Res<Toasts>,
    forms: Res<Forms>,
    lab: Res<LabState>,
    palette: Res<PaletteState>,
    entries: Res<PaletteEntries>,
    directory: Res<DirectoryState>,
    active: Res<ActiveFloor>,
    building: Res<BuildingData>,
    keyed: Query<(&UiKey, &ComputedNode, &UiGlobalTransform)>,
    inputs: Query<(&UiKey, &EditableText)>,
    scroll_areas: Query<(&UiKey, &ScrollPosition)>,
    hud: Query<&BackgroundColor, With<HudRoot>>,
    panels: Query<(), With<PanelMarker>>,
    tab_strips: Query<(), With<TabsMarker>>,
    lists: Query<(), With<ListMarker>>,
    tables: Query<(), With<TableMarker>>,
    form_roots: Query<(), With<FormMarker>>,
    input_nodes: Query<(), With<InputMarker>>,
    scroll_nodes: Query<(), With<ScrollMarker>>,
    modals: Query<(), With<ModalMarker>>,
    toast_layers: Query<(), With<ToastMarker>>,
    hud_roots: Query<(), With<HudMarker>>,
    palette_bodies: Query<(), With<PaletteMarker>>,
    directory_bodies: Query<(), With<DirectoryMarker>>,
    lab_bodies: Query<(), With<LabMarker>>,
    mut frame: Local<u64>,
) {
    *frame = frame.wrapping_add(1);

    let mut widgets: Vec<&'static str> = Vec::new();
    if !panels.is_empty() {
        widgets.push("panel");
    }
    if !tab_strips.is_empty() {
        widgets.push("tabs");
    }
    if !lists.is_empty() {
        widgets.push("list");
    }
    if !tables.is_empty() {
        widgets.push("table");
    }
    if !form_roots.is_empty() {
        widgets.push("form");
    }
    if !input_nodes.is_empty() {
        widgets.push("textinput");
    }
    if !scroll_nodes.is_empty() {
        widgets.push("scroll");
    }
    if !modals.is_empty() {
        widgets.push("modal");
    }
    if !toast_layers.is_empty() {
        widgets.push("toast");
    }
    if !hud_roots.is_empty() {
        widgets.push("hud");
    }
    if !palette_bodies.is_empty() {
        widgets.push("palette");
    }
    if !directory_bodies.is_empty() {
        widgets.push("directory");
    }
    if !lab_bodies.is_empty() {
        widgets.push("lab");
    }

    let mut values: BTreeMap<String, String> = BTreeMap::new();
    for (key, text) in &inputs {
        values.insert(key.0.clone(), text.value().to_string());
    }

    let mut nodes: BTreeMap<String, [f32; 4]> = BTreeMap::new();
    for (key, computed, transform) in &keyed {
        let factor = computed.inverse_scale_factor;
        let size = computed.size() * factor;
        let centre = transform.affine().translation * factor;
        nodes.insert(
            key.0.clone(),
            [
                centre.x - size.x / 2.0,
                centre.y - size.y / 2.0,
                size.x,
                size.y,
            ],
        );
    }

    let mut scrolls: BTreeMap<String, f32> = BTreeMap::new();
    for (key, position) in &scroll_areas {
        scrolls.insert(key.0.clone(), position.0.y);
    }

    let lab_form = forms.runtime("lab.form");
    let lab_snapshot = LabSnapshot {
        tab: lab.tab,
        list: lab.list_selected,
        table: lab.table_selected,
        submitted: lab_form.and_then(|runtime| runtime.submitted.clone()),
        refusal: lab_form.and_then(|runtime| {
            (!runtime.errors.is_empty()).then(|| refusal_text(&runtime.errors))
        }),
        attempts: lab_form.map(|runtime| runtime.attempts).unwrap_or(0),
    };
    let palette_results = palette
        .results
        .iter()
        .filter_map(|index| entries.0.get(*index))
        .map(|entry| entry.key.clone())
        .collect();
    let directory_rooms = building
        .0
        .rooms_on(directory.floor)
        .iter()
        .map(|room| room.id.clone())
        .collect();

    let snapshot = Snapshot {
        frame: *frame,
        version: UI_API_VERSION,
        focus: focus.key.clone(),
        focus_visible: focus.visible,
        modal: stack.top(),
        widgets,
        values,
        toasts: toasts
            .items
            .iter()
            .map(|item| ToastRow {
                kind: kind_code(item.kind),
                text: item.text.clone(),
            })
            .collect(),
        zoom: scale.0,
        contrast: config.contrast.code(),
        hud_background: hud
            .single()
            .map(|background| style::to_hex(background.0))
            .unwrap_or_default(),
        floor: active.level,
        lab: lab_snapshot,
        palette: PaletteSnapshot {
            open: stack.is_open("palette"),
            query: palette.query.clone(),
            active: palette.active,
            results: palette_results,
        },
        directory: DirectorySnapshot {
            open: stack.is_open("directory"),
            floor: directory.floor,
            rooms: directory_rooms,
        },
        nodes,
        scrolls,
    };
    let json = serde_json::to_string(&snapshot).unwrap_or_default();
    UI_STATE.with(|state| *state.borrow_mut() = json);
}
