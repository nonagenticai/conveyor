//! The read-only UI status surface the e2e spec drives (`window.__walkGame.ui()`).
//!
//! It publishes the frame's UI facts: the focused control's key, the open modal, the live widget
//! families (read from the marker components on spawned entities, never from a plan), every text
//! field's value, keyed display text, the toast queue, zoom and contrast, the palette/directory/lab
//! state, and each keyed node's rectangle in logical pixels so the spec can click the real
//! controls. Nothing here reads input or changes UI state.
//!
//! The two [`SystemParam`] groups keep the publish system inside Bevy's sixteen-parameter
//! system arity while still naming every dependency.

use std::cell::RefCell;
use std::collections::BTreeMap;

use bevy::ecs::system::SystemParam;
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
    texts: BTreeMap<String, String>,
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

/// The UI resources the snapshot reports.
#[derive(SystemParam)]
pub(crate) struct UiResources<'w> {
    focus: Res<'w, FocusSnapshot>,
    config: Res<'w, UiConfig>,
    scale: Res<'w, UiScale>,
    stack: Res<'w, ModalStack>,
    toasts: Res<'w, Toasts>,
    forms: Res<'w, Forms>,
    lab: Res<'w, LabState>,
    palette: Res<'w, PaletteState>,
    entries: Res<'w, PaletteEntries>,
    directory: Res<'w, DirectoryState>,
    active: Res<'w, ActiveFloor>,
    building: Res<'w, BuildingData>,
}

/// The widget-family markers, one query each.
#[derive(SystemParam)]
pub(crate) struct Markers<'w, 's> {
    panels: Query<'w, 's, (), With<PanelMarker>>,
    tab_strips: Query<'w, 's, (), With<TabsMarker>>,
    lists: Query<'w, 's, (), With<ListMarker>>,
    tables: Query<'w, 's, (), With<TableMarker>>,
    form_roots: Query<'w, 's, (), With<FormMarker>>,
    input_nodes: Query<'w, 's, (), With<InputMarker>>,
    scroll_nodes: Query<'w, 's, (), With<ScrollMarker>>,
    modals: Query<'w, 's, (), With<ModalMarker>>,
    toast_layers: Query<'w, 's, (), With<ToastMarker>>,
    hud_roots: Query<'w, 's, (), With<HudMarker>>,
    palette_bodies: Query<'w, 's, (), With<PaletteMarker>>,
    directory_bodies: Query<'w, 's, (), With<DirectoryMarker>>,
    lab_bodies: Query<'w, 's, (), With<LabMarker>>,
}

impl Markers<'_, '_> {
    fn families(&self) -> Vec<&'static str> {
        let mut widgets: Vec<&'static str> = Vec::new();
        let mut add = |present: bool, name: &'static str| {
            if present {
                widgets.push(name);
            }
        };
        add(!self.panels.is_empty(), "panel");
        add(!self.tab_strips.is_empty(), "tabs");
        add(!self.lists.is_empty(), "list");
        add(!self.tables.is_empty(), "table");
        add(!self.form_roots.is_empty(), "form");
        add(!self.input_nodes.is_empty(), "textinput");
        add(!self.scroll_nodes.is_empty(), "scroll");
        add(!self.modals.is_empty(), "modal");
        add(!self.toast_layers.is_empty(), "toast");
        add(!self.hud_roots.is_empty(), "hud");
        add(!self.palette_bodies.is_empty(), "palette");
        add(!self.directory_bodies.is_empty(), "directory");
        add(!self.lab_bodies.is_empty(), "lab");
        widgets
    }
}

/// Publishes the UI snapshot each frame, after the UI layout has been computed.
pub(crate) fn publish(
    state: UiResources,
    markers: Markers,
    keyed: Query<(&UiKey, &ComputedNode, &UiGlobalTransform, Option<&Text>)>,
    inputs: Query<(&UiKey, &EditableText)>,
    scroll_areas: Query<(&UiKey, &ScrollPosition)>,
    hud: Query<&BackgroundColor, With<HudRoot>>,
    mut frame: Local<u64>,
) {
    *frame = frame.wrapping_add(1);

    let mut values: BTreeMap<String, String> = BTreeMap::new();
    for (key, text) in &inputs {
        values.insert(key.0.clone(), text.value().to_string());
    }

    let mut nodes: BTreeMap<String, [f32; 4]> = BTreeMap::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (key, computed, transform, text) in &keyed {
        // CSS pixels, whatever the UI zoom: a pointer aimed at this rectangle must hit it.
        let factor = computed.inverse_scale_factor * state.scale.0;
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
        if let Some(text) = text {
            texts.insert(key.0.clone(), text.0.clone());
        }
    }

    let mut scrolls: BTreeMap<String, f32> = BTreeMap::new();
    for (key, position) in &scroll_areas {
        scrolls.insert(key.0.clone(), position.0.y);
    }

    let lab_form = state.forms.runtime("lab.form");
    let lab_snapshot = LabSnapshot {
        tab: state.lab.tab,
        list: state.lab.list_selected,
        table: state.lab.table_selected,
        submitted: lab_form.and_then(|runtime| runtime.submitted.clone()),
        refusal: lab_form.and_then(|runtime| {
            (!runtime.errors.is_empty()).then(|| refusal_text(&runtime.errors))
        }),
        attempts: lab_form.map(|runtime| runtime.attempts).unwrap_or(0),
    };
    let palette_results = state
        .palette
        .results
        .iter()
        .filter_map(|index| state.entries.0.get(*index))
        .map(|entry| entry.key.clone())
        .collect();
    let directory_rooms = state
        .building
        .0
        .rooms_on(state.directory.floor)
        .iter()
        .map(|room| room.id.clone())
        .collect();

    let snapshot = Snapshot {
        frame: *frame,
        version: UI_API_VERSION,
        focus: state.focus.key.clone(),
        focus_visible: state.focus.visible,
        modal: state.stack.top(),
        widgets: markers.families(),
        values,
        texts,
        toasts: state
            .toasts
            .items
            .iter()
            .map(|item| ToastRow {
                kind: kind_code(item.kind),
                text: item.text.clone(),
            })
            .collect(),
        zoom: state.scale.0,
        contrast: state.config.contrast.code(),
        hud_background: hud
            .single()
            .map(|background| style::to_hex(background.0))
            .unwrap_or_default(),
        floor: state.active.level,
        lab: lab_snapshot,
        palette: PaletteSnapshot {
            open: state.stack.is_open("palette"),
            query: state.palette.query.clone(),
            active: state.palette.active,
            results: palette_results,
        },
        directory: DirectorySnapshot {
            open: state.stack.is_open("directory"),
            floor: state.directory.floor,
            rooms: directory_rooms,
        },
        nodes,
        scrolls,
    };
    let json = serde_json::to_string(&snapshot).unwrap_or_default();
    UI_STATE.with(|state| *state.borrow_mut() = json);
}
