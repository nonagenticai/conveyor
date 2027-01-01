//! The platform plugin (F-UI6): boots the bridge, applies the browser's back/forward to the
//! world, writes the world's state back to the history, rebuilds the panel and publishes the
//! read-only surface.
//!
//! Ordering inside `PostUpdate`: the popped route requests its floor, the selection is applied
//! once the world has actually reached that floor (the world's own floor change clears the
//! selection, so a deep link must set the room after it), then the world is mirrored into the
//! history, then the panel and the surface are rebuilt. The world's scene and sheet systems run
//! in `Update`, so a floor change requested here is drawn on the next frame — history waits for
//! it ([`runtime::route_pending`]) instead of writing the old floor's route over the restored
//! deep link.

use bevy::prelude::*;

use crate::platform::bridge;
use crate::platform::panel;
use crate::platform::route::Route;
use crate::platform::runtime;
use crate::world::{ActiveFloor, PendingFloor, Selection};

/// The bridge plugin: added last, so `window.__walkGame.platform()` exists on the first frame.
pub struct PlatformPlugin;

impl Plugin for PlatformPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, boot).add_systems(
            PostUpdate,
            (
                apply_pop,
                settle_selection,
                history_sync,
                panel::sync,
                panel::account,
                bridge::publish,
            )
                .chain(),
        );
    }
}

fn boot() {
    runtime::boot();
}

/// Requests the floor a restored fragment names (a deep link on boot, or back/forward).
fn apply_pop(
    mut pending: ResMut<PendingFloor>,
    active: Res<ActiveFloor>,
    selection: Res<Selection>,
) {
    let Some(hash) = runtime::take_pop() else {
        return;
    };
    let route = Route::parse(&hash);
    let Some(level) = route.level else {
        // A fragment that names no floor leaves the world where it is: record the world's
        // own route so the mirror does not write the fragment back as a new entry.
        runtime::settle_route(Route {
            level: Some(active.level),
            room: selection.room.clone(),
            scope: route.scope,
            dest: None,
        });
        return;
    };
    pending.0 = Some(level);
    runtime::mark_pending(route);
}

/// Applies the route's room once the world has reached its floor. `world::scene` clears the
/// selection on every floor change, so the room can only be restored after that has run.
fn settle_selection(mut selection: ResMut<Selection>, active: Res<ActiveFloor>) {
    if !runtime::route_pending() {
        return;
    }
    let route = runtime::route_now();
    if route.level != Some(active.level) {
        return;
    }
    if selection.room != route.room {
        selection.room = route.room.clone();
    }
}

/// Mirrors the world's floor and selection into the URL: a changed floor or an opened sheet
/// is a history entry, so Back closes the sheet and returns to the floor that was walked.
fn history_sync(active: Res<ActiveFloor>, selection: Res<Selection>) {
    // The destination the route names stays open while the world moves under it; the screen
    // closes when it (or Esc) writes a route without one.
    let current = Route {
        level: Some(active.level),
        room: selection.room.clone(),
        scope: runtime::route_now().scope.clone(),
        dest: runtime::route_now().dest.clone(),
    };
    if runtime::route_pending() {
        // The world catches up one frame after `PendingFloor`; settle, then stay silent.
        if runtime::route_now() == current {
            runtime::settle_route(current);
        }
        return;
    }
    if current != runtime::route_now() {
        runtime::write_route(current);
    }
}
