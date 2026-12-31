//! The floor directory (F-UI4): every floor, then every room, without moving the avatar (P4.2).
//!
//! Two list boxes in one modal. The floor list opens focused on the active floor; Up/Down moves
//! and Enter changes the storey (the room list rebuilds for it). Tab reaches the room list;
//! Up/Down and Enter open the room's record — its work sheet — and close the directory.

mod people;

use bevy::input_focus::{AutoFocus, FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::ui_widgets::{ReselectListRow, ValueChange};

use crate::model::building::Building;
use crate::ui::render::Theme;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::DirectoryMarker;
use crate::ui::render::widgets::list::{self, ListRowSpec, ListSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::Tokens;
use crate::world::{BuildingData, PendingFloor, Selection};

/// The directory's live state.
#[derive(Resource, Default)]
pub struct DirectoryState {
    /// The floor whose rooms are shown (the last floor chosen).
    pub floor: u32,
    page: usize,
    /// The floor the room list was built for.
    pub shown_floor: Option<u32>,
    /// The dialog.
    pub dialog: Option<Entity>,
    /// The node holding the room list.
    pub container: Option<Entity>,
    /// The room list.
    pub rooms_list: Option<Entity>,
    /// The room rows, in order.
    pub room_rows: Vec<Entity>,
    /// What the room list shows: the page count, then id, title and subtitle of each row.
    shown: (usize, Vec<[String; 3]>),
}

/// Opens the directory on the active floor.
pub fn open(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    state: &mut DirectoryState,
    building: &Building,
    active: u32,
) {
    state.floor = active;
    state.page = 0;
    state.shown_floor = None;
    state.container = None;
    state.rooms_list = None;
    state.room_rows.clear();
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: "directory",
            title: "Directory".to_string(),
            width: 720.0,
        },
    );
    commands.entity(dialog).insert(DirectoryMarker);
    state.dialog = Some(dialog);
    // Keep the launcher before both lists in tab order. The floor list gets
    // initial focus so one Tab still goes directly to its rooms.
    people::launcher(commands, dialog, tokens, building.rooms.len());
    style::spawn_line(
        commands,
        dialog,
        tokens,
        TextRole::Hint,
        "Choose a floor to go there. Tab to rooms, then press Enter to inspect.",
    );
    let rows: Vec<ListRowSpec> = building
        .levels
        .iter()
        .map(|level| ListRowSpec {
            title: format!("{} — {}", level.code, level.title),
            subtitle: level.name.clone(),
        })
        .collect();
    let (floors_list, floor_rows) = list::spawn_list(
        commands,
        dialog,
        tokens,
        &ListSpec {
            key: "directory.floors",
            rows,
            active: Some(active as usize),
            max_height: 198.0,
        },
    );
    commands.entity(floors_list).insert(AutoFocus);
    let rows_for_observer = floor_rows.clone();
    commands.entity(floors_list).observe(
        move |change: On<ValueChange<Entity>>,
              mut commands: Commands,
              mut state: ResMut<DirectoryState>,
              mut pending: ResMut<PendingFloor>| {
            if let Some(index) = rows_for_observer
                .iter()
                .position(|row| *row == change.value)
            {
                list::select_row(&mut commands, floors_list, &rows_for_observer, Some(index));
                state.floor = index as u32;
                state.page = 0;
                pending.0 = Some(index as u32);
            }
        },
    );
    commands.entity(floors_list).observe(
        move |reselect: On<ReselectListRow>,
              mut commands: Commands,
              mut state: ResMut<DirectoryState>| {
            if let Some(index) = floor_rows.iter().position(|row| *row == reselect.row) {
                list::select_row(&mut commands, floors_list, &floor_rows, Some(index));
                state.floor = index as u32;
                state.page = 0;
            }
        },
    );
}

/// Rebuilds the room list when the chosen floor changed.
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    stack: Res<ModalStack>,
    building: Res<BuildingData>,
    mut state: ResMut<DirectoryState>,
    people: people::Roster,
    mut focus: ResMut<InputFocus>,
) {
    people.refresh(&mut commands, &theme.tokens, &building.0);
    if !stack.is_open("directory") {
        return;
    }
    let Some(dialog) = state.dialog else {
        return;
    };
    if stack.is_changed() {
        let visibility = if stack.top() == Some("directory") {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        commands.entity(dialog).insert(visibility);
    }
    if state.shown_floor == Some(state.floor) && !building.is_changed() {
        return;
    }
    let rooms = building.0.rooms_on(state.floor);
    // Bound Bevy entities even when the tenant has thousands of rooms.
    const PAGE: usize = 48;
    let pages = rooms.len().div_ceil(PAGE).max(1);
    state.page = state.page.min(pages - 1);
    let rooms = &rooms[(state.page * PAGE)..((state.page + 1) * PAGE).min(rooms.len())];
    let shown = (
        pages,
        rooms
            .iter()
            .map(|room| {
                [
                    room.id.clone(),
                    room.label.clone(),
                    format!("{} · {}", room.agent, room.role),
                ]
            })
            .collect(),
    );
    // The building is replaced whenever the workspace's records land. An unchanged list stays,
    // and a changed one keeps the keyboard: the player may be choosing a room right now.
    if state.shown_floor == Some(state.floor) && state.shown == shown {
        return;
    }
    let focused = focus.get().is_some() && focus.get() == state.rooms_list;
    if let Some(container) = state.container.take() {
        commands.entity(container).despawn();
    }
    let container = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(theme.tokens.space[0]),
            ..default()
        })
        .id();
    commands.entity(dialog).add_child(container);
    let code = building
        .0
        .level(state.floor)
        .map(|level| level.code.clone())
        .unwrap_or_default();
    style::spawn_line(
        &mut commands,
        container,
        &theme.tokens,
        TextRole::Label,
        format!("Rooms on {code}"),
    );
    if pages > 1 {
        use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
        let row = commands.spawn(style::row_node(&theme.tokens)).id();
        commands.entity(container).add_child(row);
        for (key, label, page) in [
            ("previous", "Previous", state.page.saturating_sub(1)),
            ("next", "Next", (state.page + 1).min(pages - 1)),
        ] {
            if page == state.page {
                continue;
            }
            let b = button::spawn_button(
                &mut commands,
                row,
                &theme.tokens,
                &ButtonSpec {
                    key: format!("directory.rooms.{key}"),
                    label: format!("{label} · {} / {pages}", page + 1),
                    kind: ButtonKind::Default,
                },
            );
            commands.entity(b).observe(
                move |_: On<bevy::ui_widgets::Activate>, mut state: ResMut<DirectoryState>| {
                    state.page = page;
                    state.shown_floor = None;
                },
            );
        }
    }
    let rows: Vec<ListRowSpec> = shown
        .1
        .iter()
        .map(|[_, title, subtitle]| ListRowSpec {
            title: title.clone(),
            subtitle: subtitle.clone(),
        })
        .collect();
    let ids: Vec<String> = shown.1.iter().map(|[id, ..]| id.clone()).collect();
    let (list_entity, row_entities) = list::spawn_list(
        &mut commands,
        container,
        &theme.tokens,
        &ListSpec {
            key: "directory.rooms",
            rows,
            active: None,
            max_height: 218.0,
        },
    );
    state.container = Some(container);
    state.rooms_list = Some(list_entity);
    state.room_rows = row_entities.clone();
    state.shown_floor = Some(state.floor);
    state.shown = shown;
    if focused {
        focus.set(list_entity, FocusCause::Auto);
    }
    let ids_for_observer = ids.clone();
    let rows_for_observer = row_entities;
    commands.entity(list_entity).observe(
        move |change: On<ValueChange<Entity>>,
              mut commands: Commands,
              mut stack: ResMut<ModalStack>,
              mut selection: ResMut<Selection>| {
            if let Some(index) = rows_for_observer
                .iter()
                .position(|row| *row == change.value)
            {
                list::select_row(&mut commands, list_entity, &rows_for_observer, Some(index));
                if let Some(id) = ids_for_observer.get(index) {
                    selection.room = Some(id.clone());
                }
                modal::close_modal(&mut commands, &mut stack, "directory");
            }
        },
    );
    let rows_for_reselect = state.room_rows.clone();
    commands.entity(list_entity).observe(
        move |reselect: On<ReselectListRow>,
              mut commands: Commands,
              mut stack: ResMut<ModalStack>,
              mut selection: ResMut<Selection>| {
            if let Some(index) = rows_for_reselect
                .iter()
                .position(|row| *row == reselect.row)
            {
                list::select_row(&mut commands, list_entity, &rows_for_reselect, Some(index));
                if let Some(id) = ids.get(index) {
                    selection.room = Some(id.clone());
                }
                modal::close_modal(&mut commands, &mut stack, "directory");
            }
        },
    );
}
