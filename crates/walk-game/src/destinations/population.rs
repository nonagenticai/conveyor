//! One tenant-scoped snapshot for the world, portfolio browser and position tools.
//! Work packages are optional enrichment and never block the main floor display.
use crate::{
    building::scene::SeatOffer,
    model::{
        building::{LEVELS, Room},
        population::{RecordReads, is_dynamic_room, keep_selection, project_ids, reconcile},
        portfolio_tree::PortfolioTree,
        seating::PlayerSeat,
        staffing::Staffing,
        tenant_floor,
    },
    platform::runtime,
    world::{BuildingData, FloorStale, Selection},
};
use bevy::prelude::*;
use serde_json::json;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen_futures::spawn_local;

const WBS_PROJECT_CAP: usize = 50;
type Session = (String, String);

#[derive(Default)]
struct Network {
    session: Option<Session>,
    generation: u64,
    grants: u16,
    frames: u32,
    next_refresh: f64,
    requested: bool,
    fetching: bool,
    loading: bool,
    dirty: bool,
    tree: Rc<PortfolioTree>,
    staff: Rc<Staffing>,
    rooms: Vec<Room>,
    focus: Option<String>,
}
thread_local! {static NETWORK:RefCell<Network>=RefCell::new(Network::default());}
fn with<R>(f: impl FnOnce(&mut Network) -> R) -> R {
    NETWORK.with(|n| f(&mut n.borrow_mut()))
}

pub(crate) fn tree_snapshot() -> Rc<PortfolioTree> {
    with(|n| {
        if n.session == runtime::session_key() {
            n.tree.clone()
        } else {
            default()
        }
    })
}
pub(crate) fn staffing_snapshot() -> Rc<Staffing> {
    with(|n| {
        if n.session == runtime::session_key() {
            n.staff.clone()
        } else {
            default()
        }
    })
}
pub(crate) fn loading() -> bool {
    let Some(session) = runtime::session_key() else {
        return false;
    };
    with(|n| n.session.as_ref() != Some(&session) || n.loading || n.requested)
}
pub(crate) fn refresh() {
    if runtime::session_key().is_some() {
        with(|n| n.requested = true)
    }
}

pub(crate) fn focus_station(id: &str) -> Option<u32> {
    with(|n| {
        if n.session.is_none() || n.session != runtime::session_key() {
            return None;
        }
        let level = tenant_floor::show_page(&mut n.rooms, id)?;
        n.focus = Some(id.to_owned());
        n.dirty = true;
        Some(level)
    })
}

// Equal-size manifests can have different permissions.
fn grants() -> u16 {
    const READS: [&str; 10] = [
        "programmes.list",
        "portfolios.list",
        "positions.list",
        "departments.list",
        "members.list",
        "job_catalogue.list",
        "capabilities.list",
        "job_bindings.get",
        "capability_agents.list",
        "wbs.list",
    ];
    runtime::with(|rt| {
        rt.manifest.iter().fold(0, |bits, entry| {
            READS
                .iter()
                .position(|&s| s == entry.name)
                .map_or(bits, |index| bits | (1 << index))
        })
    })
}
fn current(session: &Session, generation: u64) -> bool {
    runtime::session_key().as_ref() == Some(session)
        && with(|n| n.generation == generation && n.grants == grants())
}

/// Settles the snapshot's flags however its task ends. A task that stops early (the session
/// left and came back between two frames) would otherwise leave the floor loading for good.
struct Flight {
    generation: u64,
    finished: bool,
}
impl Drop for Flight {
    fn drop(&mut self) {
        with(|n| {
            if n.generation == self.generation {
                n.fetching = false;
                n.loading = false;
                n.requested |= !self.finished;
                n.dirty = true;
            }
        });
    }
}

fn start(session: Session, generation: u64) {
    spawn_local(async move {
        let mut flight = Flight {
            generation,
            finished: false,
        };
        // Independent paged reads run together. Neither holds the runtime borrow across an await.
        let mut hierarchy = std::pin::pin!(super::portfolio_tree::load(&session));
        let mut staffing = std::pin::pin!(super::staffing::load(&session));
        let (mut tree, mut staff) = (None, None);
        std::future::poll_fn(|cx| {
            use std::task::Poll;
            if tree.is_none()
                && let Poll::Ready(value) = hierarchy.as_mut().poll(cx)
            {
                tree = Some(value)
            }
            if staff.is_none()
                && let Poll::Ready(value) = staffing.as_mut().poll(cx)
            {
                staff = Some(value)
            }
            if tree.is_some() && staff.is_some() {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })
        .await;
        let (Some(Some(loaded)), Some(mut roster)) = (tree, staff) else {
            return;
        };
        if !current(&session, generation) {
            return;
        }
        let reads = RecordReads {
            projects: loaded.projects,
            programmes: loaded.programmes,
            portfolios: loaded.portfolios,
            positions: roster.positions.clone(),
            ..default()
        };
        let tree = Rc::new(loaded.tree);
        let authored = crate::model::building::Building::load();
        let publish = |mut staffing: Staffing| {
            staffing.resolve_scopes(&tree);
            staffing.settle_desks(reads.positions.as_ref(), &authored);
            let mut rooms = tenant_floor::rooms(reconcile(&reads), &tree, &staffing);
            crate::world::install_positions(reads.positions.as_ref(), false);
            with(|n| {
                staffing.revision = n.staff.revision.wrapping_add(1);
                n.staff = Rc::new(staffing);
                n.tree = tree.clone();
                n.loading = false;
                if runtime::granted("wbs.list") {
                    rooms.extend(
                        n.rooms
                            .iter()
                            .filter(|r| r.id.starts_with("work-package:"))
                            .cloned(),
                    );
                }
                n.rooms = rooms;
                n.dirty = true;
            });
            if super::screen::delivery_open() {
                super::state::touch();
            }
        };
        // Large organisations can browse every role before optional executor
        // details finish. Bound concurrency, never the number of assignments.
        if roster.binding_ids().len() > super::staffing::PREVIEW_LIMIT {
            let mut preview = Staffing::from_reads(&roster);
            preview.status.push_str("  Loading executor details…");
            publish(preview);
        }
        super::staffing::bindings(&session, &mut roster, || current(&session, generation)).await;
        if !current(&session, generation) {
            return;
        }
        publish(Staffing::from_reads(&roster));
        if runtime::granted("wbs.list") {
            let mut work = RecordReads::default();
            for id in reads
                .projects
                .as_ref()
                .map(project_ids)
                .unwrap_or_default()
                .into_iter()
                .take(WBS_PROJECT_CAP)
            {
                if !current(&session, generation) {
                    return;
                }
                if let Ok(value) =
                    runtime::invoke_action("wbs.list", json!({"project_id":id}), None, None).await
                {
                    work.wbs.push((id, value));
                }
            }
            if !current(&session, generation) {
                return;
            }
            with(|n| {
                n.rooms.retain(|r| !r.id.starts_with("work-package:"));
                n.rooms.extend(reconcile(&work).iter().map(|r| r.to_room()));
                n.dirty = true;
            });
        }
        flight.finished = true;
    });
}

fn dynamic(rooms: &[Room], level: u32) -> Vec<&Room> {
    rooms
        .iter()
        .filter(|r| r.level == level && is_dynamic_room(r))
        .collect()
}

/// Revalidate generated chairs when a page changes or an assignment disappears.
/// Walk the player back to their saved aisle rather than attaching a new role.
fn apply(
    rooms: &[Room],
    building: &mut BuildingData,
    stale: &mut FloorStale,
    seat: &mut PlayerSeat,
    offer: &SeatOffer,
) {
    let mut changed = false;
    for level in 0..LEVELS {
        let old = dynamic(&building.0.rooms, level);
        let new = dynamic(rooms, level);
        if old == new {
            continue;
        }
        if !seat.walks()
            && let Some(slot) = old.iter().position(|r| r.id == offer.room)
            && new
                .get(slot)
                .is_none_or(|r| r.id != offer.room || r.role != offer.role)
        {
            seat.phase = crate::model::seating::PlayerSeatPhase::Standing;
            seat.approach.clear();
            seat.aisle = None;
            seat.role.clear();
        }
        if !stale.0.contains(&level) {
            stale.0.push(level)
        }
        changed = true;
    }
    if changed {
        building.0.rooms.retain(|r| !is_dynamic_room(r));
        building.0.rooms.extend_from_slice(rooms);
    }
}

pub(crate) fn sync(
    mut building: ResMut<BuildingData>,
    mut stale: ResMut<FloorStale>,
    mut selection: ResMut<Selection>,
    mut seat: ResMut<PlayerSeat>,
    offer: Res<SeatOffer>,
    time: Res<Time>,
) {
    let session = runtime::session_key();
    let frames = runtime::sse_frames();
    let grants = grants();
    let now = time.elapsed_secs_f64();
    // A deep link or restored route can settle the selection before the tenant snapshot lands;
    // the selected station must still be paged into the drawn slots once its desk exists.
    let changed = selection.is_changed();
    let selected = selection.room.clone();
    let launch = with(|n| {
        let ended = n.session.is_some() && n.session != session;
        if n.session != session || n.grants != grants {
            *n = Network {
                session: session.clone(),
                generation: n.generation.wrapping_add(1),
                grants,
                requested: session.is_some(),
                dirty: true,
                ..default()
            };
            crate::world::install_positions(None, true);
        }
        if changed {
            n.focus = None;
        }
        if let Some(id) = selected.as_deref()
            && crate::model::population::dynamic_kind(id).is_some()
            && let Some(room) = n.rooms.iter().find(|r| r.id == id)
            && !tenant_floor::drawn(&n.rooms, room.level, id)
            && n.focus.as_deref().is_none_or(|focus| focus == id)
        {
            n.focus = Some(id.to_owned());
            n.dirty = true;
        }
        if n.dirty {
            if let Some(id) = &n.focus {
                tenant_floor::show_page(&mut n.rooms, id);
            }
            if building
                .0
                .rooms
                .iter()
                .filter(|r| is_dynamic_room(r))
                .ne(n.rooms.iter())
            {
                apply(&n.rooms, &mut building, &mut stale, &mut seat, &offer);
            }
            let settled = n.session.is_some() && !n.fetching && !n.requested;
            // Write only to drop it: any write marks the selection changed and redraws the sheet.
            if let Some(id) = selection.room.as_deref()
                && !keep_selection(&building.0.rooms, id, settled, ended)
            {
                selection.room = None;
            }
            n.dirty = false;
        }
        let session = session?;
        // Before the manifest lands every grant reads as refused: wait for it.
        if !runtime::manifest_ready() {
            return None;
        }
        if !n.requested && (n.fetching || frames == n.frames || now < n.next_refresh) {
            return None;
        }
        n.generation = n.generation.wrapping_add(1);
        n.requested = false;
        n.frames = frames;
        n.next_refresh = now + 5.;
        n.loading = true;
        n.fetching = true;
        Some((session, n.generation))
    });
    if let Some((session, generation)) = launch {
        start(session, generation)
    }
}
