//! The command palette (F-UI4): the keyboard path to every floor, room and command (P4.2).
//!
//! Ctrl/Cmd+K opens a modal with a text box and a result list. The entries are the building's
//! floors and rooms plus the shell's commands; the ranking is the native
//! [`crate::ui::palette::filter`]. Typing refilters, Up/Down moves, Enter activates: a floor
//! changes the storey, a room opens its record (changing floor first when needed), a command
//! opens the directory, the lab, contrast or zoom.

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::{ScrollIntoView, ValueChange};

use crate::platform::runtime;
use crate::ui::palette::{PaletteEntry, PaletteKind, filter};
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::PaletteMarker;
use crate::ui::render::widgets::input::{self, InputSpec};
use crate::ui::render::widgets::list::{self, ListRowSpec, ListSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::render::{Theme, UiConfig};
use crate::ui::tokens::Tokens;
use crate::world::{ActiveFloor, BuildingData, PendingFloor};

use super::{PendingRoom, directory, lab};

/// The palette's live state.
#[derive(Resource, Default)]
pub struct PaletteState {
    /// The current query text.
    pub query: String,
    /// The highlighted result (an index into `results`).
    pub active: usize,
    /// The entry indices matching the query, best first.
    pub results: Vec<usize>,
    /// A requested activation (an entry index), applied by [`activate`].
    pub activate: Option<usize>,
    /// The search box.
    pub input: Option<Entity>,
    /// The result list.
    pub list: Option<Entity>,
    /// The result rows, in display order.
    pub rows: Vec<Entity>,
    /// The dialog.
    pub dialog: Option<Entity>,
    /// The query the result list was built from.
    pub last_query: String,
}

/// The palette's entries, built once from the building and the shell.
#[derive(Resource, Default)]
pub struct PaletteEntries(pub Vec<PaletteEntry>);

/// Builds the entry list at startup.
pub(crate) fn build_entries(building: Res<BuildingData>, mut entries: ResMut<PaletteEntries>) {
    let mut list = super::command_entries();
    for level in &building.0.levels {
        list.push(PaletteEntry::new(
            format!("floor:{}", level.index),
            PaletteKind::Floor,
            format!("{} — {}", level.code, level.title),
            level.name.clone(),
        ));
    }
    for room in &building.0.rooms {
        let code = building
            .0
            .level(room.level)
            .map(|level| level.code.clone())
            .unwrap_or_default();
        list.push(PaletteEntry::new(
            format!("room:{}:{}", room.level, room.id),
            PaletteKind::Room,
            room.label.clone(),
            format!("{code} · {} · {} · {}", room.agent, room.role, room.kind),
        ));
    }
    entries.0 = list;
}

/// Opens the palette.
pub fn open(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    state: &mut PaletteState,
    entries: &[PaletteEntry],
) {
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: "palette",
            title: "Palette".to_string(),
            width: 640.0,
        },
    );
    commands.entity(dialog).insert(PaletteMarker);
    state.dialog = Some(dialog);
    style::spawn_line(
        commands,
        dialog,
        tokens,
        TextRole::Hint,
        "Type to filter · Up/Down to move · Enter to open · Esc to close",
    );
    let (_, search) = input::spawn_input(
        commands,
        dialog,
        tokens,
        &InputSpec {
            key: "palette.search".to_string(),
            label: "Search people, rooms, floors and commands".to_string(),
            hint: String::new(),
            initial: state.query.clone(),
            multiline: false,
        },
    );
    commands.entity(search).insert(AutoFocus);
    state.input = Some(search);
    state.last_query = state.query.clone();
    state.results = filter(entries, &state.query);
    state.active = 0;
    spawn_results(commands, dialog, tokens, state, entries);
}

/// Rebuilds the result list (a new list entity per query change, so the row mapping is exact).
fn spawn_results(
    commands: &mut Commands,
    dialog: Entity,
    tokens: &Tokens,
    state: &mut PaletteState,
    entries: &[PaletteEntry],
) {
    if let Some(list_entity) = state.list.take() {
        commands.entity(list_entity).despawn();
    }
    let rows: Vec<ListRowSpec> = state
        .results
        .iter()
        .map(|index| {
            let entry = &entries[*index];
            ListRowSpec {
                title: format!("{} · {}", entry.kind.label(), entry.title),
                subtitle: entry.subtitle.clone(),
            }
        })
        .collect();
    let active = if state.results.is_empty() {
        None
    } else {
        Some(state.active.min(state.results.len() - 1))
    };
    let (list_entity, row_entities) = list::spawn_list(
        commands,
        dialog,
        tokens,
        &ListSpec {
            key: "palette.results",
            rows,
            active,
            max_height: 320.0,
        },
    );
    state.list = Some(list_entity);
    state.rows = row_entities;
    commands.entity(list_entity).observe(
        |change: On<ValueChange<Entity>>,
         mut commands: Commands,
         mut state: ResMut<PaletteState>| {
            if let Some(index) = state.rows.iter().position(|row| *row == change.value) {
                let rows = state.rows.clone();
                if let Some(list_entity) = state.list {
                    list::select_row(&mut commands, list_entity, &rows, Some(index));
                }
                state.active = index;
                state.activate = state.results.get(index).copied();
            }
        },
    );
}

/// Refilters when the search text changes, and forgets the search when its session ends.
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut stack: ResMut<ModalStack>,
    mut state: ResMut<PaletteState>,
    inputs: Query<&EditableText>,
    entries: Res<PaletteEntries>,
    mut session: Local<Option<(String, String)>>,
) {
    let current = runtime::session_key();
    if *session != current {
        // Boot settling into a session must not wipe what is already being typed.
        if session.is_some() {
            modal::close_modal(&mut commands, &mut stack, "palette");
            *state = PaletteState::default();
        }
        *session = current;
    }
    if !stack.is_open("palette") {
        return;
    }
    let Some(input_entity) = state.input else {
        return;
    };
    let Ok(text) = inputs.get(input_entity) else {
        return;
    };
    let query = text.value().to_string();
    if query == state.last_query {
        return;
    }
    state.query = query.clone();
    state.last_query = query.clone();
    state.results = filter(&entries.0, &query);
    state.active = 0;
    if let Some(dialog) = state.dialog {
        spawn_results(&mut commands, dialog, &theme.tokens, &mut state, &entries.0);
    }
}

/// Up/Down move the highlight, Enter activates.
pub(crate) fn keys(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    stack: Res<ModalStack>,
    mut state: ResMut<PaletteState>,
) {
    if !stack.is_open("palette") || state.results.is_empty() {
        return;
    }
    let mut moved = false;
    if keys.just_pressed(KeyCode::ArrowDown) {
        state.active = (state.active + 1).min(state.results.len() - 1);
        moved = true;
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        state.active = state.active.saturating_sub(1);
        moved = true;
    }
    if moved {
        let rows = state.rows.clone();
        if let Some(list_entity) = state.list {
            list::select_row(&mut commands, list_entity, &rows, Some(state.active));
            if let Some(row) = rows.get(state.active) {
                commands.trigger(ScrollIntoView { entity: *row });
            }
        }
    }
    if keys.just_pressed(KeyCode::Enter) {
        state.activate = state.results.get(state.active).copied();
    }
}

/// Applies a requested activation.
#[allow(clippy::too_many_arguments)]
pub(crate) fn activate(
    mut commands: Commands,
    theme: Res<Theme>,
    mut state: ResMut<PaletteState>,
    entries: Res<PaletteEntries>,
    mut stack: ResMut<ModalStack>,
    mut floor: ResMut<PendingFloor>,
    mut pending_room: ResMut<PendingRoom>,
    mut config: ResMut<UiConfig>,
    mut scale: ResMut<UiScale>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    mut directory_state: ResMut<directory::DirectoryState>,
    mut lab_state: ResMut<lab::LabState>,
    mut walls_state: ResMut<super::walls::WallsPanelState>,
    mut pending_destination: ResMut<crate::destinations::plugin::PendingDestination>,
) {
    let Some(index) = state.activate.take() else {
        return;
    };
    let Some(entry) = entries.0.get(index) else {
        return;
    };
    let key = entry.key.clone();
    modal::close_modal(&mut commands, &mut stack, "palette");
    if let Some(rest) = key.strip_prefix("floor:") {
        if let Ok(level) = rest.parse::<u32>() {
            floor.0 = Some(level);
        }
        return;
    }
    if let Some(rest) = key.strip_prefix("room:") {
        let mut parts = rest.splitn(2, ':');
        if let (Some(level), Some(id)) = (parts.next(), parts.next())
            && let Ok(level) = level.parse::<u32>()
        {
            pending_room.0 = Some((level, id.to_string()));
        }
        return;
    }
    // A destination row (the destinations part): the plugin walks the world to its floor and
    // opens its screen; the route is the deep link.
    if let Some(path) = key.strip_prefix("dest:") {
        pending_destination.0 = Some(path.to_string());
        return;
    }
    let Some(slug) = key.strip_prefix("command:") else {
        return;
    };
    match slug {
        "directory" => directory::open(
            &mut commands,
            &theme.tokens,
            &mut stack,
            &mut directory_state,
            &building.0,
            active.level,
        ),
        "lab" => lab::open(&mut commands, &theme.tokens, &mut stack, &mut lab_state),
        "walls" => super::walls::toggle(&mut commands, &theme.tokens, &mut stack, &mut walls_state),
        "contrast" => config.contrast = config.contrast.toggled(),
        "zoom-in" => scale.0 = (scale.0 + 0.1).clamp(0.7, 2.0),
        "zoom-out" => scale.0 = (scale.0 - 0.1).clamp(0.7, 2.0),
        _ => {}
    }
}
