//! The shell (F-UI4): the game bar, the command palette, the floor directory and the UI lab.
//!
//! The shell is the keyboard path to everything the world can show: every floor, every room's
//! record, and the framework's own surfaces. It is built only from the widget families in
//! `crate::ui::render::widgets`, so the destinations part (F-UI5) consumes the same controls the
//! player has already been using.
//!
//! Keys: Ctrl/Cmd+K palette, F3 directory, F2 UI lab, F4 contrast, `[`/`]` zoom (the latter two
//! live in the render layer). Esc closes a modal through the dialog barrier.

pub(crate) mod andon;
pub mod directory;
pub mod hud;
pub(crate) mod inbox;
pub(crate) mod journal;
pub mod lab;
pub(crate) mod lift_panel;
pub(crate) mod map;
pub(crate) mod messages;
pub mod palette;
pub(crate) mod portfolio;
mod radar;
pub(crate) mod role;
mod settings;
pub(crate) mod showcase;
pub(crate) mod walls;

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;

use crate::model::building::Building;
use crate::model::prefs::{Handover, PREFS_KEY, Prefs, handover};
use crate::model::round::Round;
use crate::platform::runtime;
use crate::ui::render::widgets::modal::{self, ModalStack};
use crate::ui::render::{KeyboardCapture, Theme};
use crate::world::{ActiveFloor, Boom, BuildingData, PendingFloor, Selection};
use bevy::prelude::*;

/// A room record requested from the palette: the level to be on, and the room id.
#[derive(Resource, Default)]
pub struct PendingRoom(pub Option<(u32, String)>);

/// The modifiers held, tracked from the keyboard message stream in event order.
///
/// `ButtonInput::pressed` is rebuilt from the frame's messages, so a chord whose keydown and
/// keyup both land in one frame (a scripted press, a very fast tap) is already released by the
/// time a system reads it — the measured failure: `Ctrl+Shift+P` arrived as a lone `just_pressed`
/// P with no held modifiers. Reading the stream keeps the order: Control down, Shift down, P.
#[derive(Resource, Default)]
pub struct ShellKeys {
    control: bool,
    shift: bool,
    command: bool,
}

/// The shell plugin.
pub struct ShellPlugin;

impl Plugin for ShellPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingRoom>()
            .init_resource::<showcase::Showcase>()
            .add_systems(Update, showcase::sync)
            .init_resource::<palette::PaletteState>()
            .init_resource::<palette::PaletteEntries>()
            .init_resource::<directory::DirectoryState>()
            .init_resource::<portfolio::PortfolioPanelState>()
            .add_systems(Update, portfolio::sync)
            .init_resource::<Round>()
            .add_systems(Startup, restore_round)
            // `restore_viewpoint` runs after `follow_owner` so the role restored for the new
            // owner is not cleared by the handover in the same frame.
            .add_systems(
                Last,
                (follow_owner, restore_viewpoint, save_round, save_viewpoint).chain(),
            )
            .init_resource::<lab::LabState>()
            .init_resource::<inbox::InboxPanel>()
            .init_resource::<journal::JournalPanelState>()
            .init_resource::<messages::MessagesPanelState>()
            .init_resource::<walls::WallsPanelState>()
            .init_resource::<role::RolePanelState>()
            .init_resource::<Viewpoint>()
            .init_resource::<andon::AndonPanelState>()
            .init_resource::<lift_panel::LiftPanelState>()
            .init_resource::<map::MapState>()
            .init_resource::<ShellKeys>()
            .add_systems(Startup, palette::build_entries)
            .add_systems(
                Update,
                (
                    hud::sync,
                    hud::sync_prompt,
                    // The card lives in the layout `hud::sync` replaces.
                    hud::mission::sync.after(hud::sync),
                    hud::sync_clock,
                    settings::sync,
                    settings::repaint,
                    shortcuts,
                ),
            )
            .add_systems(
                Update,
                (palette::sync, palette::keys, palette::activate).chain(),
            )
            .add_systems(Update, (directory::sync, lab::sync, apply_pending_room))
            .add_systems(Update, (inbox::poll, inbox::sync).chain())
            .add_systems(
                Update,
                (
                    hud::sync_inbox_count,
                    hud::sync_connection,
                    hud::sync_role,
                    radar::sync,
                    lift_panel::sync,
                    map::sync,
                    andon::sync,
                    journal::sync,
                    messages::sync,
                    walls::sync,
                    role::sync,
                ),
            );
    }
}

/// Applies a room-record request once the world is on the room's floor.
fn apply_pending_room(
    mut pending: ResMut<PendingRoom>,
    active: Res<ActiveFloor>,
    mut floor: ResMut<PendingFloor>,
    mut selection: ResMut<Selection>,
) {
    let Some((level, id)) = pending.0.clone() else {
        return;
    };
    if active.level != level {
        floor.0 = Some(level);
        return;
    }
    selection.room = Some(id);
    pending.0 = None;
}

/// The shell's entry points: palette, directory and lab, from the keys or the HUD buttons.
#[allow(clippy::too_many_arguments)]
fn shortcuts(
    mut input: MessageReader<KeyboardInput>,
    (mut held, mut clean, mut lighting): (
        ResMut<ShellKeys>,
        ResMut<crate::world::CleanView>,
        ResMut<crate::world::lighting::Lighting>,
    ),
    capture: Res<KeyboardCapture>,
    mut commands: Commands,
    theme: Res<Theme>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    mut stack: ResMut<ModalStack>,
    entries: Res<palette::PaletteEntries>,
    mut palette_state: ResMut<palette::PaletteState>,
    mut directory_state: ResMut<directory::DirectoryState>,
    mut lab_state: ResMut<lab::LabState>,
    mut inbox_panel: ResMut<inbox::InboxPanel>,
    mut lift_panel: ResMut<lift_panel::LiftPanelState>,
    mut map_state: ResMut<map::MapState>,
) {
    for event in input.read() {
        let pressed = event.state == ButtonState::Pressed;
        match event.key_code {
            KeyCode::ControlLeft | KeyCode::ControlRight => held.control = pressed,
            KeyCode::ShiftLeft | KeyCode::ShiftRight => held.shift = pressed,
            KeyCode::SuperLeft | KeyCode::SuperRight => held.command = pressed,
            _ => {}
        }
        if !pressed || event.repeat {
            continue;
        }
        let command = held.control || held.command;
        // A chord typed into a focused text field is text, not a shortcut (#1970 P4.3). The
        // exception is the key that closes the surface already open: the palette's search box and
        // the lab's fields hold focus while their modal is up, and the toggles must still close
        // them. With no modal open, a text field silences every shell key below.
        let in_field = capture.typing && stack.top().is_none();
        // Ctrl/Cmd+Shift+P is the portable palette binding: Chrome reserves Ctrl/Cmd+K for its
        // omnibox search and never delivers it to the page, so K is only an alias where it does.
        if !in_field && command && held.shift && event.key_code == KeyCode::KeyP {
            toggle_palette(
                &mut commands,
                &theme.tokens,
                &mut stack,
                &mut palette_state,
                &entries.0,
            );
        }
        if !in_field && command && !held.shift && event.key_code == KeyCode::KeyK {
            toggle_palette(
                &mut commands,
                &theme.tokens,
                &mut stack,
                &mut palette_state,
                &entries.0,
            );
        }
        if !capture.blocked && !command && stack.top().is_none() {
            match event.key_code {
                KeyCode::KeyI => {
                    inbox::toggle(&mut commands, &theme.tokens, &mut stack, &mut inbox_panel)
                }
                KeyCode::KeyL => lighting.night.toggle(),
                KeyCode::KeyY => lighting.rain.toggle(),
                KeyCode::KeyC => clean.active = !clean.active,
                KeyCode::KeyB => {
                    clean.active = true;
                    clean.orbit = !clean.orbit;
                }
                KeyCode::KeyF => lift_panel.requested = true,
                KeyCode::KeyM => map_state.requested = true,
                _ => {}
            }
        }
        if !capture.typing && !command && event.key_code == KeyCode::KeyH {
            settings::toggle(&mut commands, &theme.tokens, &mut stack);
        }
        if !in_field && event.key_code == KeyCode::F3 {
            if stack.is_open("directory") {
                modal::close_modal(&mut commands, &mut stack, "directory");
            } else {
                directory::open(
                    &mut commands,
                    &theme.tokens,
                    &mut stack,
                    &mut directory_state,
                    &building.0,
                    active.level,
                );
            }
        }
        if !in_field && event.key_code == KeyCode::F2 {
            if stack.is_open("lab") {
                modal::close_modal(&mut commands, &mut stack, "lab");
            } else {
                lab::open(&mut commands, &theme.tokens, &mut stack, &mut lab_state);
            }
        }
    }
}

/// The shell's own commands, as palette entries.
pub fn command_entries() -> Vec<crate::ui::palette::PaletteEntry> {
    use crate::ui::palette::{PaletteEntry, PaletteKind};
    vec![
        PaletteEntry::new(
            "command:walls",
            PaletteKind::Command,
            "Open the wall switcher",
            "Carry a project, programme, meeting or work package across the walls",
        ),
        PaletteEntry::new(
            "command:directory",
            PaletteKind::Command,
            "Open the floor directory",
            "Every floor and every room, by keyboard",
        ),
        PaletteEntry::new(
            "command:lab",
            PaletteKind::Command,
            "Open the UI lab",
            "Every widget family, live",
        ),
        PaletteEntry::new(
            "command:contrast",
            PaletteKind::Command,
            "Toggle high contrast",
            "Black surfaces, white ink (F4)",
        ),
        PaletteEntry::new(
            "command:zoom-in",
            PaletteKind::Command,
            "Zoom the interface in",
            "The ] key",
        ),
        PaletteEntry::new(
            "command:zoom-out",
            PaletteKind::Command,
            "Zoom the interface out",
            "The [ key",
        ),
    ]
}

/// Re-exported for the HUD's buttons: the same toggles the keys reach.
pub(crate) fn toggle_palette(
    commands: &mut Commands,
    tokens: &crate::ui::tokens::Tokens,
    stack: &mut ModalStack,
    state: &mut palette::PaletteState,
    entries: &[crate::ui::palette::PaletteEntry],
) {
    if stack.is_open("palette") {
        modal::close_modal(commands, stack, "palette");
    } else {
        palette::open(commands, tokens, stack, state, entries);
    }
}

/// The HUD's directory button.
pub(crate) fn toggle_directory(
    commands: &mut Commands,
    tokens: &crate::ui::tokens::Tokens,
    stack: &mut ModalStack,
    state: &mut directory::DirectoryState,
    building: &Building,
    active: u32,
) {
    if stack.is_open("directory") {
        modal::close_modal(commands, stack, "directory");
    } else {
        directory::open(commands, tokens, stack, state, building, active);
    }
}

/// The HUD's lab button.
pub(crate) fn toggle_lab(
    commands: &mut Commands,
    tokens: &crate::ui::tokens::Tokens,
    stack: &mut ModalStack,
    state: &mut lab::LabState,
) {
    if stack.is_open("lab") {
        modal::close_modal(commands, stack, "lab");
    } else {
        lab::open(commands, tokens, stack, state);
    }
}

const ROUND_KEY: &str = "walk.round.v1";
const ROUND_OWNER_KEY: &str = "walk.round.owner";

/// The saved viewpoint as restored for the session owner now in place, and whose stored record
/// it was read from. The save half stays dormant until a change differs from that baseline, so
/// a passive boot never overwrites the stored prefs.
#[derive(Resource, Default)]
struct Viewpoint {
    /// The settled owner the restore last ran for. An unsettled session decides nothing: the
    /// restore waits for the owner before restoring or dropping the saved role and room.
    restored_for: Option<String>,
    /// The prefs as restored for `restored_for`.
    baseline: Option<Prefs>,
    /// The owner the stored record belongs to (empty: nobody's yet).
    stored_owner: String,
}

fn restore_viewpoint(
    building: Res<BuildingData>,
    mut view: ResMut<Viewpoint>,
    mut floor: ResMut<PendingFloor>,
    mut room: ResMut<PendingRoom>,
    mut boom: ResMut<Boom>,
) {
    let Some(owner) = runtime::owner() else {
        return;
    };
    if view.restored_for.as_deref() == Some(owner.as_str()) {
        return;
    }
    view.restored_for = Some(owner.clone());
    let stored = Prefs::parse(&runtime::storage_get(PREFS_KEY));
    view.stored_owner = stored.owner.clone();
    let prefs = stored.for_owner(Some(owner.as_str()));
    if let Some(title) = &prefs.role {
        role::set_role(title, &building.0);
    } else {
        role::clear_role();
    }
    boom.first_person = prefs.first_person;
    if let Some((level, saved_room)) = prefs.restore_target(runtime::boot_deep_link()) {
        floor.0 = Some(level);
        if let Some(id) = saved_room {
            room.0 = Some((level, id));
        }
    }
    view.baseline = Some(Prefs {
        owner,
        role: prefs.role.clone(),
        floor: prefs.floor,
        room: prefs.room.clone(),
        first_person: prefs.first_person,
    });
}

fn save_viewpoint(
    active: Res<ActiveFloor>,
    selection: Res<Selection>,
    boom: Res<Boom>,
    mut view: ResMut<Viewpoint>,
) {
    if view.restored_for.is_none() {
        return;
    }
    let Some(owner) = runtime::owner() else {
        return;
    };
    let prefs = Prefs {
        owner: owner.clone(),
        role: role::assumed_title(),
        floor: Some(active.level),
        room: selection.room.clone(),
        first_person: boom.first_person,
    };
    // Only a real change is saved: a passive boot restores exactly the baseline.
    if view.baseline.as_ref() == Some(&prefs) {
        return;
    }
    // A guest browsing the game never replaces a signed-in owner's stored record.
    if owner.is_empty() && !view.stored_owner.is_empty() {
        return;
    }
    view.baseline = Some(prefs.clone());
    view.stored_owner = owner;
    runtime::storage_set(PREFS_KEY, &prefs.encode());
}

fn restore_round(building: Res<BuildingData>, mut round: ResMut<Round>) {
    if let Some(saved) = Round::restore(&runtime::session_get(ROUND_KEY), &building.0) {
        *round = saved;
    }
}

/// Drops the assumed role, the round and the wall scope when somebody else's session settles,
/// so nothing one tenant's player chose is shown to, or saved for, the next.
fn follow_owner(mut round: ResMut<Round>, mut kept: Local<Option<String>>) {
    let Some(now) = runtime::owner() else {
        return;
    };
    if kept.as_deref() == Some(now.as_str()) {
        return;
    }
    // On the first settled session only the stored round has an owner to compare:
    // `restore_viewpoint` checks the role, and a deep link's wall scope is the visitor's own.
    let before = if let Some(before) = kept.take() {
        role::clear_role();
        let mut route = runtime::route_now();
        // Signing in keeps the scope the link named; leaving a tenant drops it.
        if !before.is_empty() && route.scope.take().is_some() {
            runtime::write_route(route);
        }
        before
    } else {
        runtime::session_get(ROUND_OWNER_KEY)
    };
    if handover(&before, Some(&now)) == Handover::Clear {
        *round = Round::default();
    }
    runtime::session_set(ROUND_OWNER_KEY, &now);
    *kept = Some(now);
}

fn save_round(round: Res<Round>) {
    if !round.is_changed() {
        return;
    }
    if round.pending.is_empty() {
        runtime::session_remove(ROUND_KEY);
    } else if let Ok(raw) = serde_json::to_string(&*round) {
        runtime::session_set(ROUND_KEY, &raw);
    }
}
