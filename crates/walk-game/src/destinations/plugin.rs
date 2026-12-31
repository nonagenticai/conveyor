//! The destinations plugin (P6, F-UI5): the route↔screen binding, the submits and the keys.
//!
//! The URL is the single source of which destination is open: [`route_sync`] compares the
//! platform route's `dest` with the open screen — a deep link opens it, Back closes it, and an
//! unknown path is dropped from the fragment rather than rendered as a lie. Opening from the
//! palette asks for the destination's own floor (SPEC §4.1), so the walk moves there.
//!
//! The submit systems consume a validated form from the frozen `Forms` registry and hand it to
//! the state module (the platform bridge sends it); the widget's own toast is off for these
//! forms (`FormSpec::notify = false`), because only the server's answer is an outcome.

use bevy::input::ButtonInput;
use bevy::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[cfg(target_arch = "wasm32")]
use crate::destinations::meetings::panel as meetings;

/// The meeting-room panel is wasm-only (`meetings::panel`/`session` are cfg'd on wasm32).
/// Native (test) builds get no-op shims so the plugin's system list and submit fan-out stay
/// identical on both targets.
#[cfg(not(target_arch = "wasm32"))]
mod meetings {
    use crate::ui::render::widgets::form::Forms;

    pub(super) fn sync() {}
    pub(super) fn submit(_forms: &mut Forms) {}
}

use crate::destinations::council;
use crate::destinations::population;
use crate::destinations::screen;
use crate::destinations::screens;
use crate::destinations::search;
use crate::destinations::state;
use crate::platform::route::Route;
use crate::platform::runtime;
use crate::shell::palette::PaletteEntries;
use crate::ui::palette::{PaletteEntry, PaletteKind};
use crate::ui::render::KeyboardCapture;
use crate::ui::render::widgets::form::Forms;
use crate::ui::render::widgets::modal::ModalStack;
use crate::world::{ActiveFloor, PendingFloor, Selection};

/// A destination requested from the palette, applied by [`route_sync`].
#[derive(Resource, Default)]
pub struct PendingDestination(pub Option<String>);

/// Opens a destination on the current physical station's floor.
#[derive(Resource, Default)]
pub struct PendingStationDestination(pub Option<String>);

/// Starts a work-package station entry (#3586 BGG.9): one `runs.list` row resolves the
/// package's project, then the route opens the package's own gallery; a package with no
/// resolvable project (or a role without the read) degrades to the project catalogue.
pub fn open_package_entry(card_id: &str) {
    let card = card_id.to_string();
    let session = runtime::session_key();
    spawn_local(async move {
        let project = if runtime::session_key() == session && runtime::granted("runs.list") {
            let (action, input) = crate::model::work_package::entry_lookup(&card);
            runtime::invoke_action(action, input, None, None)
                .await
                .ok()
                .and_then(|output| crate::model::work_package::project_of_runs(&output))
        } else {
            None
        };
        if runtime::session_key() != session {
            return;
        }
        let target = crate::model::work_package::entry_target(&card, project.as_deref());
        let mut route = runtime::route_now();
        route.room = None;
        route.dest = Some(target);
        runtime::write_route(route);
    });
}

/// The destinations plugin.
pub struct DestinationsPlugin;

impl Plugin for DestinationsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingDestination>()
            .init_resource::<PendingStationDestination>()
            .init_resource::<screen::ScrollSeen>()
            .add_systems(
                Startup,
                install_entries.after(crate::shell::palette::build_entries),
            )
            .add_systems(
                Update,
                (
                    route_sync,
                    population::sync,
                    meetings::sync,
                    council::sync,
                    search::track,
                    search::poll,
                    screen::sync,
                    screen::sync_navigator,
                    submit,
                    stream_frames,
                    escape,
                    screen::paint_outcomes,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                // The scroll pair follows the rebuild: the tracker keeps the wheel-tracked
                // offset, the restore re-writes it onto the panel once the reads settle.
                (screen::track_scroll, screen::restore_scroll)
                    .chain()
                    .after(screen::sync),
            );
    }
}

/// Adds every parameterless census route to the palette (a detail route needs a record id,
/// so it is reached from its screen or a deep link, never as a nameless palette row).
fn install_entries(mut entries: ResMut<PaletteEntries>) {
    for screen in screens::load() {
        if screen.path.contains(':') {
            continue;
        }
        entries.0.push(PaletteEntry::new(
            format!("dest:{}", screen.path),
            PaletteKind::Command,
            format!("Go - {}", screen.title),
            format!("{} · floor {}", screen.path, screen.level.unwrap_or(0)),
        ));
    }
}

/// Keeps the open screen equal to the route, and the world on the destination's floor.
fn route_sync(
    mut pending: ResMut<PendingDestination>,
    mut station: ResMut<PendingStationDestination>,
    active: Res<ActiveFloor>,
    mut floor: ResMut<PendingFloor>,
    mut selection: ResMut<Selection>,
    mut last_status: Local<Option<&'static str>>,
) {
    let station_path = station.0.take();
    let from_station = station_path.is_some();
    let palette_path = pending.0.take();
    if let Some(path) = station_path.or(palette_path)
        && state::open(&path)
    {
        let level = if from_station {
            active.level
        } else {
            state::open_level().unwrap_or(0)
        };
        let route = Route {
            level: Some(level),
            room: None,
            scope: runtime::route_now().scope.clone(),
            dest: Some(path),
        };
        // A player action creates a history entry. Pending then keeps the
        // mirror from writing the departing floor over that new entry.
        runtime::write_route(route.clone());
        runtime::mark_pending(route);
        if !from_station {
            floor.0 = Some(level);
        }
        selection.room = None;
    }
    let route = runtime::route_now();
    match (route.dest.clone(), state::open_path()) {
        (Some(dest), Some(open)) if dest == open => {}
        (Some(dest), _) => {
            if state::open(&dest) {
                if let Some(level) = route.level.or_else(state::open_level)
                    && level != active.level
                {
                    floor.0 = Some(level);
                }
                selection.room = route.room.clone();
            } else {
                // Not a census destination: drop it from the fragment, never render a blank.
                runtime::write_route(Route {
                    level: route.level,
                    room: route.room,
                    scope: route.scope,
                    dest: None,
                });
            }
        }
        (None, Some(_)) => state::close(),
        (None, None) => {}
    }
    // A deep link can open before sign-in publishes the manifest.
    if let Some(path) = state::open_path()
        && state::session_changed()
    {
        state::open(&path);
    } else if state::is_open() && runtime::manifest_len() != state::manifest_len() {
        state::manifest_changed();
    }
    // A read withheld while the session was unknown (`state::load_reads` returns early in
    // `Booting`) is loaded again on the first frame after the boot settles — live or demo.
    let status = runtime::status().as_str();
    if *last_status != Some(status) {
        let booted = *last_status == Some("booting");
        *last_status = Some(status);
        if booted
            && state::is_open()
            && let Some(path) = state::open_path()
        {
            state::open(&path);
        }
    }
}

/// Consumes a validated write form and sends it through the platform bridge.
fn submit(mut forms: ResMut<Forms>) {
    let Some(spec) = state::open_spec() else {
        return;
    };
    let key = screen::write_key(&spec.path);
    if let Some(object) = forms.take_submitted(key) {
        state::submit_write(object);
    }
    if let Some(action) = state::action_state() {
        let key = screen::action_key(&action.spec.action);
        if let Some(object) = forms.take_submitted(key) {
            state::action_submit(object);
        }
    }
    if spec.console
        && let Some(object) = forms.take_submitted(screen::console_key())
    {
        state::console_submit(object);
    }
    // The board's action sheet: a card's or a lane's schema form.
    if state::board_action_state().is_some()
        && let Some(object) = forms.take_submitted(screen::board_form_key())
    {
        state::board_submit(object);
    }
    meetings::submit(&mut forms);
    council::submit(&mut forms);
}

/// A live frame on the board's topic refetches the board (the issue's live-update scenario).
fn stream_frames() {
    state::stream_tick();
}

/// Esc closes the destination (unless a modal or a text field has the keyboard).
fn escape(keys: Res<ButtonInput<KeyCode>>, capture: Res<KeyboardCapture>, stack: Res<ModalStack>) {
    if !keys.just_pressed(KeyCode::Escape) || !state::is_open() || capture.blocked {
        return;
    }
    if stack.top().is_some() {
        return;
    }
    let route = runtime::route_now();
    runtime::write_route(Route {
        level: route.level,
        room: route.room,
        scope: route.scope,
        dest: None,
    });
}
