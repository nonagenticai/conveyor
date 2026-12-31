//! Tenant-driven floor population (#3684 BGG.28): the shell's fetch of the granted record
//! reads, the late-reply guard and the application of the reconciled stations to the loaded
//! building.
//!
//! The reads are fetched once per session/tenant — `GET /api/projects`, then each granted
//! action (`programmes.list`, `portfolios.list`, `positions.list` active and `wbs.list` per
//! project). Every reply is checked against the session key and generation captured when the
//! fetch started: a reply that lands after a session or tenant change is discarded, never
//! applied to another tenant's building. The reconciled stations replace the building's
//! dynamic rooms; the authored rooms stay fixed. The active floor is flagged stale so the
//! scene redraws it in place.

use std::cell::RefCell;

use bevy::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::model::building::{LEVELS, Room};
use crate::model::population::{
    Population, RecordReads, StationRecord, dynamic_kind, project_ids, reconcile,
};
use crate::platform::runtime;
use crate::world::{BuildingData, FloorStale, Selection};

/// At most this many projects' WBS trees are read in one refresh.
const WBS_PROJECT_CAP: usize = 50;

/// The session, manifest and request facts one population fetch is bound to.
#[derive(Default)]
struct Network {
    /// The session key the current stations and fetch belong to (tenant and principal).
    session: Option<(String, String)>,
    /// Bumped on every session/tenant change; a reply from an older generation is discarded.
    generation: u64,
    /// Whether a fetch is in flight.
    fetching: bool,
    /// Whether the current session/manifest/stream state has been fetched.
    fetched: bool,
    /// The manifest length the last fetch was started for.
    manifest_len: usize,
    /// The stream frame count the last fetch was started for (a new frame refreshes).
    seen_frames: u32,
    /// The reconciled stations waiting to be applied by the system.
    result: Option<Vec<StationRecord>>,
}

thread_local! {
    static NETWORK: RefCell<Network> = RefCell::new(Network::default());
}

fn with<R>(f: impl FnOnce(&mut Network) -> R) -> R {
    NETWORK.with(|network| f(&mut network.borrow_mut()))
}

/// Whether the fetch captured at `session`/`generation` is still the current one.
fn current(session: &(String, String), generation: u64) -> bool {
    with(|network| network.session.as_ref() == Some(session) && network.generation == generation)
}

/// Reads one granted action for the captured session/generation: `None` when the action is
/// not granted, the reply failed, or the reply landed after a session or tenant change.
async fn read_action(
    session: &(String, String),
    generation: u64,
    name: &str,
    input: Value,
) -> Option<Value> {
    if !runtime::granted(name) || !current(session, generation) {
        return None;
    }
    match runtime::invoke_action(name, input, None, None).await {
        Ok(output) if current(session, generation) => Some(output),
        _ => None,
    }
}

/// Fetches the granted population reads for one session/generation, then hands the reconciled
/// stations to [`sync`]. Each awaited reply is re-checked against the captured session and
/// generation, so a late reply from a previous tenant is dropped.
fn start_fetch(session: (String, String), generation: u64) {
    spawn_local(async move {
        let mut reads = RecordReads::default();
        if let Ok(value) = runtime::get_json("/api/projects?limit=200").await {
            if !current(&session, generation) {
                return;
            }
            reads.projects = Some(value);
        }
        if !current(&session, generation) {
            return;
        }
        reads.programmes = read_action(
            &session,
            generation,
            "programmes.list",
            json!({"limit": 200}),
        )
        .await;
        if !current(&session, generation) {
            return;
        }
        reads.portfolios = read_action(
            &session,
            generation,
            "portfolios.list",
            json!({"limit": 200}),
        )
        .await;
        if !current(&session, generation) {
            return;
        }
        reads.positions = read_action(
            &session,
            generation,
            "positions.list",
            json!({"status": "active"}),
        )
        .await;
        if !current(&session, generation) {
            return;
        }
        if runtime::granted("wbs.list") {
            let ids = reads.projects.as_ref().map(project_ids).unwrap_or_default();
            for id in ids.into_iter().take(WBS_PROJECT_CAP) {
                if !current(&session, generation) {
                    return;
                }
                if let Ok(output) =
                    runtime::invoke_action("wbs.list", json!({"project_id": id}), None, None).await
                {
                    if !current(&session, generation) {
                        return;
                    }
                    reads.wbs.push((id, output));
                }
            }
        }
        let stations = reconcile(&reads);
        with(|network| {
            if network.session.as_ref() == Some(&session) && network.generation == generation {
                network.result = Some(stations);
                network.fetching = false;
            }
        });
    });
}

/// The dynamic tenant stations drawn on one floor, in building order: compared before and
/// after an apply so any rendered change (a new or vanished room, or an in-place label, task,
/// role, zone or link change) marks that floor's station set moved.
fn dynamic_rooms(building: &crate::model::building::Building, level: u32) -> Vec<Room> {
    building
        .rooms_on(level)
        .into_iter()
        .filter(|room| crate::model::population::is_dynamic_room(room))
        .map(Room::clone)
        .collect()
}

/// Applies one population to the building: the authored rooms stay fixed, the dynamic rooms
/// become this population's stations, every floor whose dynamic station set changed — by id
/// or by any rendered field — is listed in `stale` so the active floor rebuilds in place and
/// any cached root on another listed floor is invalidated, and the sheet's selection is
/// reconciled whether or not anything changed: a room that vanished is cleared and a room
/// that exists is re-marked so the sheet rebuilds for a station restored from the fragment
/// after this population landed.
///
/// `session_clear` marks the empty apply a session or tenant change runs before the new
/// population lands. It removes the previous tenant's stations but keeps a selection naming
/// a dynamic station id (`<kind>:<record_id>`): on a reload the fragment's room is restored
/// before sign-in completes, and the population apply that follows keeps the room when the
/// station exists and clears it when it vanished, so a changed tenant still loses the old
/// selection while the reload keeps its restored station.
fn apply_population(
    building: &mut crate::model::building::Building,
    population: &Population,
    stale: &mut FloorStale,
    selection: &mut Selection,
    session_clear: bool,
) {
    let before: Vec<Vec<Room>> = (0..LEVELS)
        .map(|level| dynamic_rooms(building, level))
        .collect();
    population.apply_to_building(building);
    for (index, previous) in before.iter().enumerate() {
        let level = index as u32;
        if &dynamic_rooms(building, level) != previous && !stale.0.contains(&level) {
            stale.0.push(level);
        }
    }
    match selection.room.clone() {
        Some(id) if building.rooms.iter().any(|room| room.id == id) => {
            selection.room = Some(id);
        }
        // The session/tenant-change clear removes the previous tenant's stations before the
        // new population lands; a dynamic station selection is left to the population apply
        // to reconcile (kept when the station exists, cleared when it vanished), not cleared
        // here. Authored-room clearing is unchanged.
        Some(id) if session_clear && dynamic_kind(&id).is_some() => {
            selection.room = Some(id);
        }
        Some(_) => selection.room = None,
        None => {}
    }
}

/// The population system: starts one fetch per session/tenant (again when the manifest or a
/// stream frame moves), drops a reply from a previous session, and applies the reconciled
/// stations to the loaded building.
pub(crate) fn sync(
    mut building: ResMut<BuildingData>,
    mut stale: ResMut<FloorStale>,
    mut selection: ResMut<Selection>,
) {
    let session = runtime::session_key();
    let frames = runtime::sse_frames();
    let manifest_len = runtime::manifest_len();
    let launch = with(|network| {
        let mut changed = false;
        if network.session != session {
            network.session = session.clone();
            network.generation += 1;
            network.fetching = false;
            network.fetched = false;
            network.manifest_len = manifest_len;
            network.seen_frames = frames;
            network.result = None;
            changed = true;
        }
        let Some(session) = session.clone() else {
            return (changed, None);
        };
        if network.fetching {
            return (changed, None);
        }
        if network.fetched && network.manifest_len == manifest_len && network.seen_frames == frames
        {
            return (changed, None);
        }
        network.fetching = true;
        network.fetched = true;
        network.manifest_len = manifest_len;
        network.seen_frames = frames;
        (changed, Some((session, network.generation)))
    });

    if launch.0 {
        // A session or tenant change: the previous tenant's stations never stay on the floor.
        // A selection naming a dynamic station id survives for the population reconcile.
        let mut cleared = Population::new();
        cleared.apply_stations(Vec::new());
        apply_population(&mut building.0, &cleared, &mut stale, &mut selection, true);
    }
    if let Some((session, generation)) = launch.1 {
        start_fetch(session, generation);
    }

    let pending = with(|network| {
        if network.session == runtime::session_key() {
            network.result.take()
        } else {
            None
        }
    });
    let Some(stations) = pending else {
        return;
    };
    let mut population = Population::new();
    population.apply_stations(stations);
    apply_population(
        &mut building.0,
        &population,
        &mut stale,
        &mut selection,
        false,
    );
}
