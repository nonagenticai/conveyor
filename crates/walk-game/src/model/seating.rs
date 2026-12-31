//! Seat occupancy: the deterministic seat plan and the seated-agent state machine.
//!
//! Every desk room's figure — the one spawned for it, in the floor's layout order — is that
//! desk's seated agent. The plan is plain data (no renderer, no ECS), so the native tests drive
//! the whole machine: assigned → moving → seated → released → returning → standing. A seat walk
//! is committed movement, not free walking: the figure walks the straight line to its point and
//! takes no collision map, so a desk in the way can no longer pin it against the desk face and
//! leave the sit never completing.
//!
//! Neither rig includes a seated clip. The renderer blends a procedural leg pose over
//! the idle clip as the player or colleague settles by [`SEATED_DROP`].

use bevy_ecs::component::Component;
use bevy_ecs::resource::Resource;
use bevy_math::Vec2;

use super::building::Building;
use super::collision::{AVATAR_RADIUS, Aabb2, COLLEAGUE_RADIUS, CharacterBody, CollisionMap};
use super::simulation::{WallClock, WorkCycle};
use super::traversal::Shaft;

/// The chair's offset from the station body: `spawn_chair` puts the task chair here, and the
/// seat is the chair.
pub const CHAIR_Z: f32 = 0.62;
/// The colleague's standing point beside the station — the figure's spawn and its return point.
pub const STANDING_X: f32 = 1.35;
pub const STANDING_Z: f32 = 0.55;
/// A colleague's pace to and from the seat, in metres per second — slower than the avatar's
/// walk, so the shift reads as a person rather than a courier.
pub const SEAT_SPEED: f32 = 1.05;
/// Arrival epsilon at the seat or the standing point, in metres.
pub const SEAT_ARRIVE: f32 = 0.04;
/// How far the figure is lowered when seated, in metres (see the module note on the pose).
pub const SEATED_DROP: f32 = 0.35;
/// Start work during the first few seconds of play. Spread the starts
/// across each floor rather than seating a whole row at once.
pub const SHIFT_START: f32 = 0.8;
pub const SHIFT_STAGGER: f32 = 1.25;

/// One colleague's place in the occupancy machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatingPhase {
    /// Assigned to the seat, standing at the station until the shift starts.
    Assigned,
    /// Walking to the seat.
    Moving,
    /// Seated at the desk.
    Seated,
    /// Released: walking back toward the standing point.
    Returning,
    /// Standing at the station again; waiting for the next work interval.
    Standing,
}

/// One colleague's seat assignment: where it stands, where it sits, when the shift starts and
/// where the machine currently is.
#[derive(Debug, Clone, PartialEq)]
pub struct SeatAssignment {
    /// The standing point beside the station (the figure's spawn and its return point).
    pub home: Vec2,
    /// The chair beside the station.
    pub seat: Vec2,
    /// Seconds after the floor is furnished before the walk starts (staggered by spawn index).
    pub start_after: f32,
    /// The current phase.
    pub phase: SeatingPhase,
    /// The colleague's work pace: the shift's working/idle cycle, advanced against the floor's
    /// clock by [`advance_paces`] (#2147 G1970.P4.2). A freshly planted colleague starts out
    /// working, like every [`WorkCycle`].
    pub pace: WorkCycle,
    /// The assignment's own clock, advanced by [`SeatAssignment::advance`].
    age: f32,
}

impl SeatAssignment {
    /// A fresh assignment: the colleague stands until the shift starts.
    pub fn new(home: Vec2, seat: Vec2, start_after: f32) -> Self {
        Self {
            home,
            seat,
            start_after,
            phase: SeatingPhase::Assigned,
            pace: WorkCycle::default(),
            age: 0.0,
        }
    }

    /// Advance one step: the clock runs, and Moving/Returning walk a straight line toward the
    /// target. The walk is committed — it goes to the point, not around it — so the floor's
    /// collision map does not stop it: a seat walk is not free walking, and `colliders` is taken
    /// only so a test can place a solid between the figure and its seat and prove the walk walks
    /// through it. Returns the phase after the step.
    pub fn advance(
        &mut self,
        position: &mut Vec2,
        _colliders: &CollisionMap,
        dt: f32,
    ) -> SeatingPhase {
        self.age += dt;
        match self.phase {
            SeatingPhase::Assigned => {
                if self.age >= self.start_after {
                    self.phase = SeatingPhase::Moving;
                }
            }
            SeatingPhase::Moving | SeatingPhase::Returning => {
                let target = match self.phase {
                    SeatingPhase::Moving => self.seat,
                    _ => self.home,
                };
                let to_target = target - *position;
                let distance = to_target.length();
                if distance <= SEAT_ARRIVE {
                    *position = target;
                    self.phase = match self.phase {
                        SeatingPhase::Moving => SeatingPhase::Seated,
                        _ => SeatingPhase::Standing,
                    };
                } else {
                    // A seat walk is not free walking: the figure has committed to one point —
                    // a colleague to its desk, a player to their chair — so it moves to that
                    // point directly instead of sweeping around whatever already stands between
                    // it and the target. An earlier version resolved the step with
                    // `colliders.resolve`, and a desk in the way pinned the figure against the
                    // desk face forever: the walk to the seat never completed. The collision
                    // sweep is for walking *around* the floor; a seated figure walks *to* its
                    // seat.
                    let step = to_target * ((SEAT_SPEED * dt) / distance).min(1.0);
                    *position += step;
                }
            }
            SeatingPhase::Seated | SeatingPhase::Standing => {}
        }
        self.phase
    }

    /// A player claiming this chair takes precedence even mid-stride. An
    /// assignment that has yet to start waits until the player walks away.
    pub fn make_room(&mut self, player: &PlayerSeat) -> bool {
        if player.walks() || player.seat != self.seat {
            return false;
        }
        if matches!(self.phase, SeatingPhase::Moving | SeatingPhase::Seated) {
            self.phase = SeatingPhase::Returning;
        }
        self.phase == SeatingPhase::Assigned
    }

    /// Release the seat: only a seated colleague stands and returns. A release while the
    /// colleague is still walking to the desk leaves the assignment alone — the release is
    /// "while occupying the seat".
    pub fn release(&mut self) {
        if self.phase == SeatingPhase::Seated {
            self.phase = SeatingPhase::Returning;
        }
    }

    /// Whether the colleague currently occupies the seat.
    pub fn seated(&self) -> bool {
        self.phase == SeatingPhase::Seated
    }
}

/// Advance every colleague's work cycle against the floor's clock, flipping each pace at the
/// boundaries the clock has reached. Returns how many cycles flipped on this call.
///
/// The decision is the model's — plain cycles and the floor's clock, no ECS and no renderer —
/// and the cycles arrive as mutable references so the caller decides which figures they belong
/// to (the wasm scene hands over the colleagues it spawned). The native tests drive the exact
/// boundary steps (#2147 G1970.P4.2).
pub fn advance_paces(cycles: &mut [&mut WorkCycle], clock: &WallClock) -> usize {
    let mut flipped = 0;
    for cycle in cycles.iter_mut() {
        if cycle.tick(clock) {
            flipped += 1;
        }
    }
    flipped
}

/// The player's own place in the seat machine (#2147 G1970.P2.1), the same shape as a
/// colleague's [`SeatAssignment`] but driven by a keyed action instead of a shift clock: the
/// player claims a desk's chair on demand and gives it back on demand.
///
/// `Free` is the only state that walks. While the player is anywhere else the avatar's motion is
/// held by the caller (`world::input::move_avatar`), so the seat the player sits in is the seat
/// the model says it is — never a position the player steered to by accident.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerSeatPhase {
    /// Walking: no seat is held, and the avatar answers to the player's keys.
    Free,
    /// Claimed: walking to the chair.
    Sitting,
    /// Occupying the chair.
    Seated,
    /// Released: walking back to the point the player stood at when the seat was claimed.
    Standing,
}

/// A physical chair relative to its station, independent of any tenant position.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chair {
    Desk,
    Left,
    Right,
    Rear,
}

impl Chair {
    pub fn choices(kind: &str) -> &'static [Self] {
        match kind {
            "desk" => &[Self::Desk],
            "council" => &[Self::Left, Self::Right, Self::Rear],
            _ => &[],
        }
    }

    pub fn position(self, station: Vec2) -> Vec2 {
        station
            + match self {
                Self::Desk => Vec2::new(0., CHAIR_Z),
                Self::Left => Vec2::new(-0.8, 0.92),
                Self::Right => Vec2::new(0.8, 0.92),
                Self::Rear => Vec2::new(0., -0.92),
            }
    }
}

/// A guide targets the fixed chair, even when the colleague is out on a walk.
/// Recheck this snapshot against the active floor before taking the seat.
#[derive(Debug, Clone)]
pub struct SeatDestination {
    pub floor: u32,
    pub room: String,
    pub chair: Chair,
    pub station: Vec2,
}

impl SeatDestination {
    pub fn aisle(&self) -> Vec2 {
        chair_aisle(self.chair.position(self.station), self.station)
    }
}

fn chair_aisle(seat: Vec2, station: Vec2) -> Vec2 {
    let behind = seat + Vec2::Y * 0.74_f32.copysign(seat.y - station.y);
    // A desk that backs onto a lift has no room behind its chair. Step in from beside the
    // desk, on the opposite side to the colleague's own standing mark.
    if backs_onto_a_lift(behind) {
        station + Vec2::new(-STANDING_X, STANDING_Z)
    } else {
        behind
    }
}

/// Too close to a lift for the route planner, which keeps ten centimetres round a body.
fn backs_onto_a_lift(point: Vec2) -> bool {
    lifts().any(|cabin| {
        cabin
            .expand(AVATAR_RADIUS + 0.10)
            .contains(point.x, point.y)
    })
}

fn lifts() -> impl Iterator<Item = Aabb2> {
    [Shaft::Main, Shaft::Kata].into_iter().map(Shaft::cabin)
}

/// The player's seat: where they stood when they claimed the chair, the chair, and the phase.
///
/// Pure data, like [`SeatAssignment`]: no renderer and no ECS, so the native tests drive the
/// whole machine and the scene only reads its answers.
#[derive(Debug, Clone, PartialEq, Resource)]
pub struct PlayerSeat {
    /// The point the player stood at when the seat was claimed — where standing returns them.
    pub home: Vec2,
    /// The chair the player claimed.
    pub seat: Vec2,
    /// The current phase.
    pub phase: PlayerSeatPhase,
    /// The role the seat carries, named by the panel while the player occupies it.
    pub role: String,
    /// Clear waypoints to the aisle side of the chair, consumed before settling.
    pub approach: std::collections::VecDeque<Vec2>,
    /// First step when leaving the chair.
    pub aisle: Option<Vec2>,
    /// A chair behind a council table faces the opposite direction.
    pub reverse: bool,
}

impl Default for PlayerSeat {
    fn default() -> Self {
        Self {
            home: Vec2::ZERO,
            seat: Vec2::ZERO,
            phase: PlayerSeatPhase::Free,
            role: String::new(),
            approach: Default::default(),
            aisle: None,
            reverse: false,
        }
    }
}

impl PlayerSeat {
    /// Whether the avatar answers to the player's keys: only a free player walks.
    pub fn walks(&self) -> bool {
        self.phase == PlayerSeatPhase::Free
    }

    /// Whether the player currently occupies the seat.
    pub fn seated(&self) -> bool {
        self.phase == PlayerSeatPhase::Seated
    }

    /// Claim the seat. Only a free player can claim one, and only a desk carries a seat: the
    /// caller decides both and hands over the chair, the point the player stands at and the role
    /// the seat carries. Returns whether the claim took.
    pub fn claim(&mut self, home: Vec2, seat: Vec2, role: impl Into<String>) -> bool {
        if !self.walks() {
            return false;
        }
        self.home = home;
        self.seat = seat;
        self.role = role.into();
        self.reverse = false;
        self.phase = PlayerSeatPhase::Sitting;
        true
    }

    /// Reach the aisle side via the same planner as a guided walk. Only the
    /// short final step enters the chair collider. On a detour, stand up in
    /// the aisle instead of forcing a second trip around the desk.
    pub fn claim_at_station(
        &mut self,
        start: Vec2,
        seat: Vec2,
        station: Vec2,
        role: String,
        map: &CollisionMap,
    ) -> bool {
        let colleague = CharacterBody {
            x: station.x + STANDING_X,
            z: station.y + STANDING_Z,
            radius: COLLEAGUE_RADIUS,
        };
        let aisle = chair_aisle(seat, station);
        // A seated colleague will vacate the chair. A visitor may already
        // occupy their standing mark, in which case leave it by the shortest path.
        let displaced = colleague.overlaps(start.x, start.y, AVATAR_RADIUS + 0.10);
        let reserved = if displaced {
            &[][..]
        } else {
            std::slice::from_ref(&colleague)
        };
        // A guided arrival can be inside the planner's extra 10 cm clearance
        // band in a narrow aisle. Permit a straight, body-width passage there.
        let clear = |from: Vec2, to: Vec2| {
            let delta = to - from;
            let toward = Vec2::new(colleague.x, colleague.z) - from;
            let nearest = from
                + delta
                    * (toward.dot(delta) / delta.length_squared().max(f32::EPSILON)).clamp(0., 1.);
            map.bounds.expand(-AVATAR_RADIUS).contains(to.x, to.y)
                && (displaced || !colleague.overlaps(nearest.x, nearest.y, AVATAR_RADIUS))
                && map.solids.iter().copied().chain(lifts()).all(|solid| {
                    solid
                        .expand(AVATAR_RADIUS)
                        .segment_entry(from.to_array(), to.to_array())
                        .is_none()
                })
        };
        let corner = Vec2::new(start.x, aisle.y);
        let path = if clear(start, aisle) {
            std::collections::VecDeque::from([aisle])
        } else if clear(start, corner) && clear(corner, aisle) {
            std::collections::VecDeque::from([corner, aisle])
        } else if let Some(path) = super::navigation::plan(start, aisle, map, reserved, false) {
            path
        } else {
            return false;
        };
        let length: f32 = path
            .iter()
            .scan(start, |previous, &next| {
                let distance = previous.distance(next);
                *previous = next;
                Some(distance)
            })
            .sum();
        // Pin navigation can snap to a nearby tile or go around a partition.
        // Neither is a safe invitation to walk the last leg through furniture.
        // The side of a chair that backs onto a lift is reached round the front of its desk.
        let behind = seat + Vec2::Y * 0.74_f32.copysign(seat.y - station.y);
        let detour = if backs_onto_a_lift(behind) { 7. } else { 3.5 };
        if path.back() != Some(&aisle) || length > start.distance(aisle) + detour {
            return false;
        }
        let home = if displaced || path.len() > 1 {
            aisle
        } else {
            start
        };
        if !self.claim(home, seat, role) {
            return false;
        }
        self.reverse = seat.y < station.y;
        self.aisle = (home != aisle).then_some(aisle);
        self.approach = path;
        true
    }

    /// Give the seat back. Only an occupying player stands: a player still walking to the chair
    /// is left walking, exactly as a colleague still walking to its desk is not released.
    pub fn release(&mut self) -> bool {
        if !self.seated() {
            return false;
        }
        // Retrace the short entry step before returning to a nearby start.
        self.approach.extend(self.aisle.take());
        self.phase = PlayerSeatPhase::Standing;
        self.role.clear();
        true
    }

    /// Follow the planned approach before stepping into the chair collider.
    pub fn advance(
        &mut self,
        position: &mut Vec2,
        _colliders: &CollisionMap,
        dt: f32,
    ) -> PlayerSeatPhase {
        match self.phase {
            PlayerSeatPhase::Sitting | PlayerSeatPhase::Standing => {
                let target = self.approach.front().copied().unwrap_or(match self.phase {
                    PlayerSeatPhase::Sitting => self.seat,
                    _ => self.home,
                });
                let to_target = target - *position;
                let distance = to_target.length();
                if distance <= SEAT_ARRIVE {
                    *position = target;
                    if self.approach.pop_front().is_some() {
                        return self.phase;
                    }
                    self.phase = match self.phase {
                        PlayerSeatPhase::Sitting => PlayerSeatPhase::Seated,
                        _ => PlayerSeatPhase::Free,
                    };
                    // Walking is restored the moment the seat is let go, whether the player
                    // arrived on the chair or back at the point they stood.
                    if self.phase == PlayerSeatPhase::Free {
                        self.role.clear();
                    }
                } else {
                    // A seat walk is not free walking: the figure has committed to one point —
                    // a colleague to its desk, a player to their chair — so it moves to that
                    // point directly instead of sweeping around whatever already stands between
                    // it and the target. An earlier version resolved the step with
                    // `colliders.resolve`, and a desk in the way pinned the figure against the
                    // desk face forever: the walk to the seat never completed. The collision
                    // sweep is for walking *around* the floor; a seated figure walks *to* its
                    // seat.
                    let step = to_target * ((SEAT_SPEED * dt) / distance).min(1.0);
                    *position += step;
                }
            }
            PlayerSeatPhase::Free | PlayerSeatPhase::Seated => {}
        }
        self.phase
    }
}

/// One station's plan facts the seat assignment reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeatCandidate {
    /// Whether the station is a desk — the only kind that seats an agent.
    pub desk: bool,
    pub x: f32,
    pub z: f32,
}

/// The deterministic seat plan for one floor, in figure-spawn order: each desk station's own
/// figure — spawned for it at its layout index — is its seated agent, and the seat is the chair
/// beside the station. Boards, councils and server racks stand. No randomness and no clock: the
/// plan is a pure function of the station list.
pub fn seat_plan(stations: &[SeatCandidate]) -> Vec<Option<SeatAssignment>> {
    stations
        .iter()
        .enumerate()
        .map(|(index, station)| {
            if !station.desk {
                return None;
            }
            let origin = Vec2::new(station.x, station.z);
            Some(SeatAssignment::new(
                origin + Vec2::new(STANDING_X, STANDING_Z),
                origin + Vec2::new(0.0, CHAIR_Z),
                SHIFT_START + index as f32 * SHIFT_STAGGER,
            ))
        })
        .collect()
}

/// The station the seat control offers, as `(chair, room, role)`: the nearest one within
/// `range` whose room still carries a role. Pure, so the native tests drive the reach without
/// a renderer, and so the seat the player takes is named by the floor — a room with no role
/// offers no seat rather than inventing one. The reach belongs to the caller: the floor passes
/// its own workstation reach, the model decides only which station that reach offers. Moved
/// here from the wasm-gated scene (#2147), where it never ran in the native suite.
pub fn seat_offer(
    position: Vec2,
    stations: &[(Vec2, String, String)],
    range: f32,
) -> Option<(Vec2, String, String)> {
    stations
        .iter()
        .filter(|(_, _, role)| !role.is_empty())
        .filter(|(chair, _, _)| (chair - position).length() <= range)
        .min_by(|left, right| {
            let a = (left.0 - position).length();
            let b = (right.0 - position).length();
            a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(chair, room, role)| (*chair, room.clone(), role.clone()))
}

/// Whether the seat control's stand control is offered: only an occupying player stands,
/// exactly as [`PlayerSeat::release`] refuses anyone else. Pure, so the gate is tested without
/// a world — and now natively, in the suite that actually runs (#2147).
pub fn stand_offered(phase: PlayerSeatPhase) -> bool {
    phase == PlayerSeatPhase::Seated
}

/// The seat control's take key. The e2e spec clicks and reads by these and by nothing else: the
/// seat's whole surface is keyed, never positioned.
pub const SEAT_TAKE_KEY: &str = "world.seat.take";
/// The seat control's stand key, offered only while the player occupies the chair.
pub const SEAT_STAND_KEY: &str = "world.seat.stand";
/// The keyed line that names the role the player has taken, live only while they occupy it.
pub const SEAT_ROLE_KEY: &str = "world.seat.role";

/// Which control family the seat layer is wearing. The wasm layer rebuilds the layer when
/// this changes; the decision of WHICH family is made here, natively, so it is tested.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub enum SeatFamily {
    /// The take button, within reach of a station that carries a role.
    Take,
    /// The stand button and the role line, while the player occupies the chair.
    Seated,
}

/// The seat control's family decision, pure: seated -> Seated; walking with an offer in
/// reach -> Take; otherwise no control. Mirrors the wasm shell's branch so the shell only
/// spawns/culls and the decision is tested here.
pub fn seat_family(seat: &PlayerSeat, offer: Option<(Vec2, String, String)>) -> Option<SeatFamily> {
    if seat.seated() {
        Some(SeatFamily::Seated)
    } else if seat.walks() && offer.is_some() {
        Some(SeatFamily::Take)
    } else {
        None
    }
}

/// What the seat-control layer does this frame: the rebuild decision, extracted from the wasm
/// shell (`world::input::sync_seat_controls`) so it is tested natively (#2387 G1970.N1.1). The
/// shell matches this and keeps the despawn/spawn/insert; the decision of WHICH is made here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatLayerAction {
    /// No layer, no control: nothing to do.
    Skip,
    /// The control went away: despawn the stale layer.
    Despawn,
    /// No layer, control wanted: spawn the wanted family.
    Spawn(SeatFamily),
    /// A stale family: despawn it and rebuild onto the wanted family.
    Rebuild(SeatFamily),
}

/// The seat-control layer's rebuild decision, pure: the family the layer wears (`existing`)
/// against the family this frame wants (`wanted`). The shell's cull — despawn a stale layer,
/// skip an already-correct one, spawn a new one — is exactly this, so a defect in the cull is
/// caught by `cargo test` instead of dying behind the wasm gate.
pub fn seat_layer_action(
    existing: Option<SeatFamily>,
    wanted: Option<SeatFamily>,
) -> SeatLayerAction {
    match (existing, wanted) {
        (None, None) => SeatLayerAction::Skip,
        (Some(_), None) => SeatLayerAction::Despawn,
        (None, Some(family)) => SeatLayerAction::Spawn(family),
        (Some(current), Some(wanted)) if current == wanted => SeatLayerAction::Skip,
        (Some(_), Some(wanted)) => SeatLayerAction::Rebuild(wanted),
    }
}

/// The stations the seat control may offer on one floor, as (chair, room, role): a station
/// whose room carries a role on the building's own data. Pure — the wasm shell hands over the
/// station bodies' (x, z, room) and this decides which offer a seat. A room with no role
/// offers no seat.
pub fn seatable_stations(
    building: &Building,
    level: u32,
    stations: &[(f32, f32, String)],
) -> Vec<(Vec2, String, String)> {
    let roles: std::collections::HashMap<&str, &str> = building
        .rooms_on(level)
        .into_iter()
        .map(|room| (room.id.as_str(), room.role.as_str()))
        .collect();
    stations
        .iter()
        .filter_map(|(x, z, room)| {
            roles
                .get(room.as_str())
                .map(|role| (Vec2::new(*x, *z), room.clone(), role.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::collision::Aabb2;

    #[test]
    fn claiming_a_chair_holds_the_shift_and_releases_an_occupant() {
        let mut player = PlayerSeat::default();
        let mut colleague = SeatAssignment::new(Vec2::X, Vec2::Y, 1.);
        assert!(!colleague.make_room(&player));
        assert!(player.claim(Vec2::ZERO, Vec2::Y, "Designer"));
        assert!(colleague.make_room(&player));
        for phase in [SeatingPhase::Moving, SeatingPhase::Seated] {
            colleague.phase = phase;
            assert!(!colleague.make_room(&player));
            assert_eq!(colleague.phase, SeatingPhase::Returning);
        }
        colleague.seat = Vec2::X;
        colleague.phase = SeatingPhase::Seated;
        assert!(!colleague.make_room(&player));
        assert!(colleague.seated());
    }

    #[test]
    fn station_claim_rounds_the_desk_and_leaves_the_returning_colleague_room() {
        let mut map = CollisionMap::default();
        let top = Aabb2::from_centre(0., 0., 1.75, 0.93);
        map.add(top);
        map.add(Aabb2::from_centre(0., CHAIR_Z, 0.60, 0.60));
        let colleague = Vec2::new(STANDING_X, STANDING_Z);
        let seat = Vec2::Y * CHAIR_Z;
        for mut position in [Vec2::new(0., -0.90), colleague, Vec2::Y * 2.] {
            let mut player = PlayerSeat::default();
            assert!(player.claim_at_station(position, seat, Vec2::ZERO, "agent".into(), &map));
            for _ in 0..500 {
                player.advance(&mut position, &map, 0.04);
                assert!(!top.contains(position.x, position.y));
                if player.seated() {
                    assert_eq!(position, seat);
                    assert!(player.release());
                } else if player.walks() {
                    break;
                }
            }
            assert!(player.walks());
            assert!(position.distance(colleague) > AVATAR_RADIUS + COLLEAGUE_RADIUS);
            assert!(position.y > CHAIR_Z + 0.30 + AVATAR_RADIUS);
        }
    }

    #[test]
    fn guided_desk_visits_can_reach_the_chair() {
        use crate::building::{StationKind, colleague_body, plan_floor, register_station};
        let building = Building::load();
        let mut blocked = vec![];
        for level in &building.levels {
            let stations = plan_floor(&building, level.index).unwrap().stations;
            let mut map = CollisionMap::default();
            let bodies: Vec<_> = stations.iter().map(colleague_body).collect();
            for station in &stations {
                register_station(&mut map, station);
            }
            for station in stations.iter().filter(|s| s.kind == StationKind::Desk) {
                let origin = Vec2::new(station.x, station.z);
                let seat = origin + Vec2::Y * CHAIR_Z;
                let goal = origin + Vec2::new(STANDING_X, STANDING_Z);
                let path =
                    super::super::navigation::plan(Vec2::new(-3., 4.2), goal, &map, &bodies, true)
                        .unwrap();
                let start = *path.back().unwrap();
                if !PlayerSeat::default().claim_at_station(
                    start,
                    seat,
                    origin,
                    station.room.clone(),
                    &map,
                ) {
                    blocked.push((station.room.clone(), start - origin));
                }
            }
        }
        assert!(blocked.is_empty(), "{blocked:?}");
    }

    #[test]
    fn blocked_chair_keeps_the_player_in_control() {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_centre(0., 1.42, 4., 1.));
        let mut player = PlayerSeat::default();
        assert!(!player.claim_at_station(
            Vec2::Y * 3.,
            Vec2::Y * CHAIR_Z,
            Vec2::ZERO,
            "agent".into(),
            &map
        ));
        assert!(player.walks());
    }

    /// A desk like the floor's: the body plus the chair in front, the box the seat sits inside.
    fn desk_map() -> CollisionMap {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_centre(0.0, 0.45, 1.9, 2.28));
        map
    }

    #[test]
    fn the_plan_seats_each_desks_own_figure_in_spawn_order() {
        let stations = [
            SeatCandidate {
                desk: true,
                x: -13.07,
                z: -6.96,
            },
            SeatCandidate {
                desk: false,
                x: 4.92,
                z: -3.29,
            },
            SeatCandidate {
                desk: false,
                x: 0.22,
                z: -6.53,
            },
            SeatCandidate {
                desk: false,
                x: 4.92,
                z: -0.05,
            },
            SeatCandidate {
                desk: true,
                x: -4.85,
                z: -2.1,
            },
        ];
        let plan = seat_plan(&stations);
        assert_eq!(plan.len(), stations.len());
        assert!(plan[1].is_none() && plan[2].is_none() && plan[3].is_none());
        let first = plan[0].as_ref().expect("the first desk is seated");
        assert_eq!(
            first.home,
            Vec2::new(-13.07 + STANDING_X, -6.96 + STANDING_Z)
        );
        assert_eq!(first.seat, Vec2::new(-13.07, -6.96 + CHAIR_Z));
        assert_eq!(first.phase, SeatingPhase::Assigned);
        assert!(!first.seated());
        let last = plan[4].as_ref().expect("the last desk is seated");
        assert_eq!(last.home, Vec2::new(-4.85 + STANDING_X, -2.1 + STANDING_Z));
        assert_eq!(last.seat, Vec2::new(-4.85, -2.1 + CHAIR_Z));
        // Deterministic stagger: the spawn order sets the start, never a clock or a RNG.
        assert_eq!(first.start_after, SHIFT_START);
        assert_eq!(last.start_after, SHIFT_START + 4.0 * SHIFT_STAGGER);
        // The plan is pure: the same stations plan the same seats.
        assert_eq!(seat_plan(&stations), plan);
    }

    #[test]
    fn the_machine_runs_assigned_moving_seated_released_returning_standing() {
        let map = desk_map();
        let home = Vec2::new(STANDING_X, STANDING_Z);
        let seat = Vec2::new(0.0, CHAIR_Z);
        let mut assignment = SeatAssignment::new(home, seat, 1.0);
        let mut position = home;
        // Assigned: the shift has not started, so nobody moves.
        for _ in 0..30 {
            assert_eq!(
                assignment.advance(&mut position, &map, 0.016),
                SeatingPhase::Assigned
            );
        }
        assert_eq!(position, home);
        // Moving: the straight line closes on the chair.
        let mut saw_moving = false;
        for step in 0..1000 {
            let phase = assignment.advance(&mut position, &map, 0.016);
            if phase == SeatingPhase::Moving {
                saw_moving = true;
            }
            if phase == SeatingPhase::Seated {
                assert!(saw_moving, "the walk passed through Moving");
                assert_eq!(position, seat, "the colleague arrives on the chair");
                assert!(assignment.seated());
                // Seated holds: further steps do not move the colleague.
                for _ in 0..10 {
                    assert_eq!(
                        assignment.advance(&mut position, &map, 0.016),
                        SeatingPhase::Seated
                    );
                }
                assert_eq!(position, seat);
                break;
            }
            assert!(step < 999, "the walk to the seat must arrive");
        }
        // Released: the colleague stands and returns toward the spawn.
        assignment.release();
        assert_eq!(assignment.phase, SeatingPhase::Returning);
        assert!(!assignment.seated());
        for step in 0..1000 {
            let phase = assignment.advance(&mut position, &map, 0.016);
            if phase == SeatingPhase::Standing {
                assert_eq!(position, home, "the colleague returns to its station");
                break;
            }
            assert!(step < 999, "the return must arrive");
        }
        // Only the floor routine schedules another work interval.
        for _ in 0..10 {
            assert_eq!(
                assignment.advance(&mut position, &map, 0.016),
                SeatingPhase::Standing
            );
        }
        assert_eq!(position, home);
    }

    #[test]
    fn a_release_before_the_seat_is_occupied_is_ignored() {
        let map = desk_map();
        let home = Vec2::new(STANDING_X, STANDING_Z);
        let mut assignment = SeatAssignment::new(home, Vec2::new(0.0, CHAIR_Z), 0.0);
        let mut position = home;
        assignment.advance(&mut position, &map, 0.016);
        assert_eq!(assignment.phase, SeatingPhase::Moving);
        assignment.release();
        assert_eq!(
            assignment.phase,
            SeatingPhase::Moving,
            "a colleague still walking to the desk is not released"
        );
        for _ in 0..1000 {
            if assignment.advance(&mut position, &map, 0.016) == SeatingPhase::Seated {
                break;
            }
        }
        assert!(assignment.seated());
        assignment.release();
        assert_eq!(assignment.phase, SeatingPhase::Returning);
    }

    #[test]
    fn the_player_claims_a_seat_takes_its_role_and_the_stand_action_returns_it() {
        let map = desk_map();
        let home = Vec2::new(STANDING_X, STANDING_Z);
        let seat = Vec2::new(0.0, CHAIR_Z);
        let role = "Solution design agent";
        let mut player = PlayerSeat::default();
        // Free walks, and nothing is held.
        assert!(player.walks());
        assert!(!player.seated());
        assert_eq!(player.phase, PlayerSeatPhase::Free);
        // A seated player cannot claim a second seat: one player, one seat.
        assert!(player.claim(home, seat, role));
        assert_eq!(player.phase, PlayerSeatPhase::Sitting);
        assert!(
            !player.walks(),
            "walking is held while the seat is walked to"
        );
        assert!(!player.claim(home, seat, role), "a second claim is refused");
        // Sitting walks the straight line onto the chair, as a colleague's does.
        let mut position = home;
        let mut saw_sitting = false;
        for step in 0..1000 {
            let phase = player.advance(&mut position, &map, 0.016);
            if phase == PlayerSeatPhase::Sitting {
                saw_sitting = true;
            }
            if phase == PlayerSeatPhase::Seated {
                assert!(saw_sitting, "the walk passed through Sitting");
                assert_eq!(position, seat, "the player arrives on the chair");
                assert!(player.seated());
                assert_eq!(player.role, role, "the panel names the seat's role");
                // Seated holds: further steps do not move the player.
                for _ in 0..10 {
                    assert_eq!(
                        player.advance(&mut position, &map, 0.016),
                        PlayerSeatPhase::Seated
                    );
                }
                assert_eq!(position, seat);
                break;
            }
            assert!(step < 999, "the walk to the seat must arrive");
        }
        // The stand action returns the seat: the player walks home and walking is restored.
        assert!(player.release());
        assert_eq!(player.phase, PlayerSeatPhase::Standing);
        assert!(!player.seated());
        assert!(
            !player.release(),
            "a player who is not seated is not released twice"
        );
        for step in 0..1000 {
            let phase = player.advance(&mut position, &map, 0.016);
            if phase == PlayerSeatPhase::Free {
                assert_eq!(position, home, "the player returns to where they stood");
                assert!(player.walks(), "walking is restored");
                assert_eq!(player.role, "", "the role goes with the seat");
                break;
            }
            assert!(step < 999, "the return must arrive");
        }
        // Free is terminal until the next claim.
        for _ in 0..10 {
            assert_eq!(
                player.advance(&mut position, &map, 0.016),
                PlayerSeatPhase::Free
            );
        }
        assert_eq!(position, home);
        // And the seat can be claimed again.
        assert!(player.claim(home, seat, role));
    }

    #[test]
    fn a_release_while_the_player_is_still_walking_to_the_seat_is_ignored() {
        let map = desk_map();
        let home = Vec2::new(STANDING_X, STANDING_Z);
        let mut player = PlayerSeat::default();
        player.claim(home, Vec2::new(0.0, CHAIR_Z), "agent");
        let mut position = home;
        player.advance(&mut position, &map, 0.016);
        assert_eq!(player.phase, PlayerSeatPhase::Sitting);
        assert!(
            !player.release(),
            "a player still walking to the chair is not released"
        );
        assert_eq!(player.phase, PlayerSeatPhase::Sitting);
        for _ in 0..1000 {
            if player.advance(&mut position, &map, 0.016) == PlayerSeatPhase::Seated {
                break;
            }
        }
        assert!(player.seated());
        assert!(player.release());
        assert_eq!(player.phase, PlayerSeatPhase::Standing);
    }

    /// A seat walk is committed movement, not free walking: it takes no collision map and walks
    /// straight to its point, so a desk between the figure and the chair can no longer pin it
    /// against the desk face forever and leave the sit never completing (#2147 P2.1). The walk
    /// reaches the chair whatever stands in the way.
    #[test]
    fn the_player_walk_reaches_its_chair_whatever_stands_in_the_way() {
        // A solid wall directly between where the player stood and the chair. Under the old
        // collision-resolved walk this pinned the player against the wall's south face forever
        // and the sit never completed; the committed walk walks straight through it (#2147 P2.1).
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_centre(0.0, 1.5, 4.0, 0.3));
        let home = Vec2::new(0.0, 2.5);
        let seat = Vec2::new(0.0, CHAIR_Z);
        let mut player = PlayerSeat::default();
        player.claim(home, seat, "agent");
        let mut position = home;
        let mut arrived = false;
        for _ in 0..1000 {
            if player.advance(&mut position, &map, 0.016) == PlayerSeatPhase::Seated {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "the sit walk completes through the solid");
        assert_eq!(position, seat, "the player ends on the chair");
    }

    /// The colleague's seat walk has the same contract: a solid between it and its chair no
    /// longer stops it from reaching the chair.
    #[test]
    fn the_colleague_walk_reaches_its_seat_whatever_stands_in_the_way() {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_centre(0.0, 1.5, 4.0, 0.3));
        let home = Vec2::new(0.0, 2.5);
        let seat = Vec2::new(0.0, 0.62);
        let mut assignment = SeatAssignment::new(home, seat, 0.0);
        let mut position = home;
        let mut arrived = false;
        for _ in 0..1000 {
            if assignment.advance(&mut position, &map, 0.016) == SeatingPhase::Seated {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "the seat walk completes through the solid");
        assert_eq!(position, seat, "the colleague ends on the chair");
    }

    /// The colleague paces ride the floor's clock: every cycle flips at the model's own
    /// boundaries — `WORK_FOR` in, `IDLE_FOR` after — and the clock the flips are measured
    /// against advances by exactly one [`STEP`] per tick, so the test cannot drift from the
    /// model's arithmetic (#2147 G1970.P4.2).
    #[test]
    fn the_colleague_paces_flip_at_the_clocks_work_and_idle_boundaries() {
        use crate::model::simulation::{Pace, STEP};
        let mut clock = WallClock::default();
        let mut cycles = [WorkCycle::new(), WorkCycle::new()];
        assert_eq!(cycles[0].pace(), Pace::Working);
        assert_eq!(cycles[1].pace(), Pace::Working);

        // Both boundary steps are computed from STEP, never written down: the first flip is
        // the tick that carries the clock to WORK_FOR, the second IDLE_FOR further on.
        let first = WorkCycle::WORK_FOR.as_nanos().div_ceil(STEP.as_nanos()) as usize;
        let second = first + WorkCycle::IDLE_FOR.as_nanos().div_ceil(STEP.as_nanos()) as usize;
        let mut flips: Vec<(usize, Pace)> = Vec::new();
        for index in 1..=(second + 10) {
            clock.tick();
            let mut paces: Vec<&mut WorkCycle> = cycles.iter_mut().collect();
            let flipped = advance_paces(&mut paces, &clock);
            if flipped > 0 {
                // The cycles share the floor's clock, so they flip on the same step.
                assert_eq!(flipped, 2, "the cycles flip together");
                flips.push((index, cycles[0].pace()));
            }
            // The clock the paces flip against is the floor's own: one STEP per tick, to the
            // nanosecond — the fact the boundary steps above are computed from.
            assert_eq!(clock.elapsed(), STEP * index as u32);
        }
        assert_eq!(flips, vec![(first, Pace::Idle), (second, Pace::Working)]);
        assert_eq!(first, 1200);
        assert_eq!(second, 1500);
    }

    /// The seat the control offers is the nearest station in reach that carries a role: a room
    /// with no role offers no seat rather than inventing one, and a station out of reach is not
    /// offered at all. The reach is the caller's — the floor passes its own workstation reach.
    /// Moved here from the wasm-gated scene (#2147), where it never ran in the native suite.
    #[test]
    fn the_seat_offer_is_the_nearest_station_in_reach_that_carries_a_role() {
        let range = 3.0;
        let near = Vec2::new(1.0, 0.0);
        let far = Vec2::new(40.0, 0.0);
        let stations = vec![
            (far, "op1".to_owned(), "Operator".to_owned()),
            (near, "op9".to_owned(), String::new()),
            (
                Vec2::new(2.0, 0.0),
                "op8".to_owned(),
                "Solution design agent".to_owned(),
            ),
        ];
        let position = Vec2::ZERO;
        assert_eq!(
            seat_offer(position, &stations, range),
            Some((
                Vec2::new(2.0, 0.0),
                "op8".to_owned(),
                "Solution design agent".to_owned()
            ))
        );
        assert_eq!(seat_offer(position, &[], range), None);
        let out_of_reach = vec![(far, "op1".to_owned(), "Operator".to_owned())];
        assert_eq!(seat_offer(position, &out_of_reach, range), None);
    }

    /// Only an occupying player stands, exactly as `PlayerSeat::release` refuses anyone else:
    /// the stand control and the model's own gate are the one decision.
    #[test]
    fn only_an_occupying_player_is_offered_the_stand_control() {
        assert!(stand_offered(PlayerSeatPhase::Seated));
        assert!(!stand_offered(PlayerSeatPhase::Free));
        assert!(!stand_offered(PlayerSeatPhase::Sitting));
        assert!(!stand_offered(PlayerSeatPhase::Standing));
    }

    /// The seat control's family decision, the one the wasm shell used to make inside a
    /// `#[cfg(target_family = "wasm")]` branch that the native suite never compiled (#2147).
    /// Occupying wears the stand family; walking with an offer in reach wears the take family;
    /// every other phase — including the two transitions, which neither walk nor occupy — wears
    /// nothing, so the layer is culled rather than left showing a stale control.
    #[test]
    fn the_seat_family_follows_the_phase_and_the_offer() {
        // A fresh offer per call: the decision takes it by value, exactly as the shell's call site
        // hands over the one the reach computed.
        let offer = || {
            Some((
                Vec2::new(1.0, 0.0),
                "op9".to_owned(),
                "Solution design agent".to_owned(),
            ))
        };

        let occupying = PlayerSeat {
            phase: PlayerSeatPhase::Seated,
            ..PlayerSeat::default()
        };
        assert_eq!(seat_family(&occupying, offer()), Some(SeatFamily::Seated));
        // Occupying wears the stand family even with no offer in reach.
        assert_eq!(seat_family(&occupying, None), Some(SeatFamily::Seated));

        let walking = PlayerSeat {
            phase: PlayerSeatPhase::Free,
            ..PlayerSeat::default()
        };
        assert_eq!(seat_family(&walking, offer()), Some(SeatFamily::Take));
        assert_eq!(seat_family(&walking, None), None);

        // Both transitions are neither walking nor occupying: no control, whatever the offer.
        for phase in [PlayerSeatPhase::Sitting, PlayerSeatPhase::Standing] {
            let between = PlayerSeat {
                phase,
                ..PlayerSeat::default()
            };
            assert_eq!(seat_family(&between, offer()), None);
            assert_eq!(seat_family(&between, None), None);
        }
    }

    /// The floor's own station list decides what the seat control may offer: a station whose room
    /// carries a role on that floor becomes a seat, and a station whose room sits on another floor
    /// — or does not exist — offers nothing. Grounded on the embedded building, level 5, where
    /// `op9` carries `Solution design agent`.
    #[test]
    fn only_stations_whose_room_carries_a_role_on_that_floor_are_seatable() {
        let building = Building::load();
        let level = 5;

        // A room id that really exists but lives on another floor: not a seat here.
        let off_floor = building
            .rooms
            .iter()
            .find(|room| room.level != level)
            .expect("the embedded building carries rooms on more than one floor")
            .id
            .clone();

        let stations = vec![
            (1.5, -2.5, "op9".to_owned()),
            (3.5, -2.5, off_floor),
            (5.5, -2.5, "no-such-room".to_owned()),
        ];
        assert_eq!(
            seatable_stations(&building, level, &stations),
            vec![(
                Vec2::new(1.5, -2.5),
                "op9".to_owned(),
                "Solution design agent".to_owned()
            )]
        );
        // A floor with no such stations offers none, rather than inventing a seat.
        assert!(seatable_stations(&building, level, &[]).is_empty());
    }
}
