//! The guest's opening mission: five objectives around the sample contract.
//! The state machine sees plain facts, so the browser supplies the world and
//! the tests supply a table. Nothing here is a tenant record.

use bevy_ecs::prelude::Resource;
use bevy_math::Vec2;

use super::collision::{Aabb2, CharacterBody, CollisionMap};
use super::navigation::{ClickWalk, NavigationStep};
use super::traversal::{LIFT_DOOR, LIFT_X};

/// The contract board stands on Operations 1, turned toward the arrival point.
pub const HOME: u32 = 5;
pub const BOARD: Vec2 = Vec2::new(-5.9, 2.6);
pub const BOARD_YAW: f32 = 0.2;
pub const BOARD_SIZE: Vec2 = Vec2::new(2., 1.5);
const BOARD_DEPTH: f32 = 0.10;

/// The operations desk, by its authored room and workspace.
pub const DESK_ROOM: &str = "op4";
/// B3 opens at street level.
pub const STREET: u32 = 8;

const LOBBY: Vec2 = Vec2::new(LIFT_X, LIFT_DOOR + 0.94);
/// Reading distance at the board. The arrival point is well outside it.
const READ_RANGE: f32 = 1.75;
const DESK_RANGE: f32 = 2.;
/// A trail shorter than this would lie under the player's feet.
const TRAIL_MIN: f32 = 1.2;
const REPLAN: f32 = 0.6;
const BANNER_SECONDS: f32 = 6.;

/// The direction the board faces on the floor.
pub fn board_normal() -> Vec2 {
    Vec2::new(BOARD_YAW.sin(), BOARD_YAW.cos())
}

/// Where a visitor stands to read the board.
pub fn board_stand() -> Vec2 {
    BOARD + board_normal() * 1.2
}

/// The turned board's axis-aligned solid.
pub fn board_solid() -> Aabb2 {
    let (sin, cos) = BOARD_YAW.sin_cos();
    Aabb2::from_centre(
        BOARD.x,
        BOARD.y,
        BOARD_SIZE.x * cos + BOARD_DEPTH * sin,
        BOARD_SIZE.x * sin + BOARD_DEPTH * cos,
    )
}

/// Whether the board can be read from here: close, and from the front.
pub fn reads_board(position: Vec2) -> bool {
    let offset = position - BOARD;
    offset.length() <= READ_RANGE && offset.dot(board_normal()) > 0.25
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Reach,
    Open,
    Clear,
    Visit,
    Street,
}

impl Step {
    pub const COUNT: usize = 5;

    pub fn number(self) -> usize {
        self as usize + 1
    }

    /// The stable code published for the browser specs.
    pub fn code(self) -> &'static str {
        match self {
            Self::Reach => "reach",
            Self::Open => "open",
            Self::Clear => "clear",
            Self::Visit => "visit",
            Self::Street => "street",
        }
    }

    fn next(self) -> Option<Self> {
        match self {
            Self::Reach => Some(Self::Open),
            Self::Open => Some(Self::Clear),
            Self::Clear => Some(Self::Visit),
            Self::Visit => Some(Self::Street),
            Self::Street => None,
        }
    }

    fn done(self, facts: &Facts) -> bool {
        match self {
            Self::Reach => {
                facts.contract_open || facts.floor == HOME && reads_board(facts.position)
            }
            Self::Open => facts.contract_open,
            Self::Clear => facts.contract_open && facts.cleared,
            Self::Visit => {
                facts.floor == HOME
                    && facts
                        .desk
                        .is_some_and(|desk| desk.distance(facts.position) <= DESK_RANGE)
            }
            Self::Street => facts.floor == STREET,
        }
    }
}

/// What the world observed this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts {
    pub floor: u32,
    pub position: Vec2,
    /// The sample contract is on screen.
    pub contract_open: bool,
    /// All four sample scenarios are passed on it.
    pub cleared: bool,
    /// The colleague at the operations desk, when the floor has one.
    pub desk: Option<Vec2>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    Playing,
    /// Seconds of completion banner left.
    Banner(f32),
    Finished,
}

/// What the HUD draws. Distance is separate, so a countdown never rebuilds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Objective {
        step: Step,
        text: &'static str,
    },
    /// Dismissed, with a control to bring the objective back.
    Resume,
    Banner,
    /// Finished, with a control to play it again.
    Replay,
}

impl Card {
    pub fn code(self) -> &'static str {
        match self {
            Self::Objective { step, .. } => step.code(),
            Self::Resume => "dismissed",
            Self::Banner | Self::Replay => "complete",
        }
    }
}

#[derive(Default, Resource)]
pub struct Mission {
    step: Step,
    phase: Phase,
    dismissed: bool,
    floor: u32,
    /// Shares the walker's planner and trail, and never steers the player.
    guide: ClickWalk,
    planned: Option<(u32, Vec2, Vec2)>,
    metres: Option<u32>,
}

impl Mission {
    /// Advance past every objective the world already satisfies.
    pub fn observe(&mut self, facts: &Facts, dt: f32) {
        self.floor = facts.floor;
        if let Phase::Banner(left) = self.phase {
            self.phase = if left > dt {
                Phase::Banner(left - dt)
            } else {
                Phase::Finished
            };
        }
        while self.playing() && self.step.done(facts) {
            // The showcase can advance the mission while route planning is
            // suspended. Never offer the previous objective's walk on return.
            self.clear_guide();
            match self.step.next() {
                Some(next) => self.step = next,
                None => self.phase = Phase::Banner(BANNER_SECONDS),
            }
        }
    }

    fn playing(&self) -> bool {
        self.phase == Phase::Playing && !self.dismissed
    }

    pub fn dismiss(&mut self) {
        self.dismissed = true;
        self.clear_guide();
    }

    /// Bring back a dismissed objective, or start again after the last one.
    pub fn resume(&mut self) {
        if self.phase == Phase::Playing {
            self.dismissed = false;
        } else {
            *self = Self::default();
        }
    }

    pub fn card(&self) -> Card {
        match self.phase {
            Phase::Banner(_) => Card::Banner,
            Phase::Finished => Card::Replay,
            Phase::Playing if self.dismissed => Card::Resume,
            Phase::Playing => Card::Objective {
                step: self.step,
                text: self.objective(),
            },
        }
    }

    fn away(&self) -> bool {
        self.floor != HOME && self.step != Step::Street
    }

    fn objective(&self) -> &'static str {
        if self.away() {
            return "Ride the lift back to O1";
        }
        match self.step {
            Step::Reach => "Walk to the contract board",
            Step::Open => "Open Contract 813",
            Step::Clear => "Run the scenarios: clear 4 / 4",
            Step::Visit => "Visit the operations desk",
            Step::Street => "Ride the lift to B3, street level",
        }
    }

    /// Metres to the objective along the walking route.
    pub fn distance(&self) -> String {
        match self.metres {
            None => String::new(),
            Some(0 | 1) => "Here".into(),
            Some(metres) => format!("{metres} m"),
        }
    }

    /// The trail to draw, and whether it ends at the lift.
    pub fn trail(&self) -> Option<(&ClickWalk, bool)> {
        self.walk_target(self.floor)?;
        Some((&self.guide, self.away() || self.step == Step::Street))
    }

    /// The HUD can offer the walk only while this floor has a usable route.
    /// Use the planned endpoint: for a visit it stops beside the colleague,
    /// not at the occupied centre of their desk. Arrival never opens a sheet.
    pub fn walk_target(&self, floor: u32) -> Option<Vec2> {
        if self.playing() && self.floor == floor {
            self.guide.target(floor)
        } else {
            None
        }
    }

    fn target(&self, desk: Option<Vec2>) -> Option<Vec2> {
        if !self.playing() {
            None
        } else if self.away() {
            Some(LOBBY)
        } else {
            match self.step {
                Step::Reach | Step::Open | Step::Clear => Some(board_stand()),
                Step::Visit => desk,
                Step::Street => Some(LOBBY),
            }
        }
    }

    /// Plan on a new objective or after real movement, not every frame.
    pub fn route(&mut self, facts: &Facts, map: &CollisionMap, characters: &[CharacterBody]) {
        self.floor = facts.floor;
        let Some(target) = self.target(facts.desk) else {
            self.clear_guide();
            return;
        };
        let position = facts.position;
        if position.distance(target) < TRAIL_MIN {
            self.clear_guide();
            self.metres = Some(0);
            return;
        }
        let stale = self.planned.is_none_or(|(floor, end, from)| {
            floor != facts.floor || end != target || from.distance(position) > REPLAN
        });
        if !stale {
            return;
        }
        self.planned = Some((facts.floor, target, position));
        if self.step == Step::Visit && !self.away() {
            self.guide.visit(facts.floor, target, DESK_ROOM, "");
        } else {
            self.guide.request(facts.floor, target);
        }
        self.guide.steer(NavigationStep {
            floor: facts.floor,
            position,
            colliders: map,
            characters,
            speed: 1.,
            dt: 0.,
        });
        let metres = self
            .guide
            .directions(facts.floor, position)
            .map_or(position.distance(target), |route| route.remaining);
        self.metres = Some(metres.ceil() as u32);
    }

    fn clear_guide(&mut self) {
        if self.planned.take().is_some() {
            self.guide.cancel();
        }
        self.metres = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::{colleague_body, plan_floor};
    use crate::model::building::Building;
    use crate::model::collision::AVATAR_RADIUS;
    use crate::model::layout::{DYNAMIC_SLOTS, SPAWN_POINT, dynamic_footprint};
    use crate::model::seating::CHAIR_Z;
    use crate::model::traversal::{Shaft, stairwell};

    fn spawn() -> Vec2 {
        Vec2::new(SPAWN_POINT.0, SPAWN_POINT.1)
    }

    /// The floor's desks and colleagues, with the board in place.
    fn floor(level: u32) -> (CollisionMap, Vec<CharacterBody>, Option<Vec2>) {
        let plan = plan_floor(&Building::load(), level).expect("the floor plans");
        let mut map = CollisionMap::default();
        for station in &plan.stations {
            let (w, d) = station.kind.footprint();
            map.add(Aabb2::from_centre(station.x, station.z, w, d));
        }
        if level == HOME {
            map.add(board_solid());
        }
        let desk = plan
            .stations
            .iter()
            .find(|station| station.room == DESK_ROOM)
            .map(|station| {
                let body = colleague_body(station);
                Vec2::new(body.x, body.z)
            });
        (
            map,
            plan.stations.iter().map(colleague_body).collect(),
            desk,
        )
    }

    fn facts(floor: u32, position: Vec2) -> Facts {
        Facts {
            floor,
            position,
            ..Default::default()
        }
    }

    fn step(mission: &Mission) -> &'static str {
        mission.card().code()
    }

    #[test]
    fn the_chain_plays_in_order_to_the_banner_and_replays() {
        let (.., desk) = floor(HOME);
        let mut mission = Mission::default();
        mission.observe(&facts(HOME, spawn()), 0.1);
        assert_eq!(step(&mission), "reach");
        mission.observe(&facts(HOME, board_stand()), 0.1);
        assert_eq!(step(&mission), "open");
        let mut open = facts(HOME, board_stand());
        open.contract_open = true;
        mission.observe(&open, 0.1);
        assert_eq!(step(&mission), "clear");
        open.cleared = true;
        mission.observe(&open, 0.1);
        assert_eq!(step(&mission), "visit");
        let mut visit = facts(HOME, desk.expect("the operations desk") + Vec2::X * 1.2);
        visit.desk = desk;
        mission.observe(&visit, 0.1);
        assert_eq!(step(&mission), "street");
        mission.observe(&facts(STREET, LOBBY), 0.1);
        assert_eq!(mission.card(), Card::Banner);
        mission.observe(&facts(STREET, LOBBY), BANNER_SECONDS);
        assert_eq!(mission.card(), Card::Replay);
        mission.resume();
        assert_eq!(step(&mission), "reach");
    }

    #[test]
    fn later_places_do_not_skip_earlier_objectives() {
        let (.., desk) = floor(HOME);
        let mut mission = Mission::default();
        let mut early = facts(HOME, desk.expect("the operations desk"));
        early.desk = desk;
        mission.observe(&early, 0.1);
        mission.observe(&facts(STREET, LOBBY), 0.1);
        assert_eq!(step(&mission), "reach");
        // Opening the sample from the HUD also counts as finding the board.
        early.contract_open = true;
        mission.observe(&early, 0.1);
        assert_eq!(step(&mission), "clear");
    }

    #[test]
    fn dismissing_pauses_progress_and_resume_keeps_the_step() {
        let (map, people, _) = floor(HOME);
        let mut mission = Mission::default();
        let start = facts(HOME, spawn());
        mission.observe(&facts(HOME, board_stand()), 0.1);
        mission.route(&start, &map, &people);
        assert!(mission.trail().is_some());
        mission.dismiss();
        let mut open = start;
        open.contract_open = true;
        mission.observe(&open, 0.1);
        mission.route(&start, &map, &people);
        assert_eq!(mission.card(), Card::Resume);
        assert!(mission.trail().is_none());
        assert!(mission.distance().is_empty());
        mission.resume();
        assert_eq!(step(&mission), "open");
    }

    #[test]
    fn another_floor_points_back_to_the_lift() {
        let (map, people, _) = floor(3);
        let mut mission = Mission::default();
        let away = facts(3, spawn());
        mission.observe(&away, 0.1);
        mission.route(&away, &map, &people);
        assert!(
            matches!(mission.card(), Card::Objective { text, .. } if text.contains("back to O1"))
        );
        let (guide, lift) = mission.trail().expect("a trail to the lift");
        assert!(lift);
        assert_eq!(guide.target(3), Some(LOBBY));
    }

    #[test]
    fn every_objective_has_a_walkable_trail_and_a_distance() {
        let (map, people, desk) = floor(HOME);
        for (step, from) in [
            (Step::Reach, spawn()),
            (Step::Visit, board_stand()),
            (Step::Street, desk.expect("the operations desk") + Vec2::X),
        ] {
            let mut mission = Mission {
                step,
                ..Default::default()
            };
            let mut now = facts(HOME, from);
            now.desk = desk;
            mission.route(&now, &map, &people);
            let (guide, _) = mission.trail().expect("a route");
            assert!(!guide.trail(HOME, from).is_empty(), "{step:?}");
            assert!(mission.distance().ends_with(" m"), "{step:?}");
        }
    }

    #[test]
    fn the_card_offers_only_the_current_walkable_endpoint() {
        let (map, people, desk) = floor(HOME);
        let mut mission = Mission::default();
        let mut now = facts(HOME, spawn());
        now.desk = desk;
        mission.route(&now, &map, &people);
        assert_eq!(mission.walk_target(HOME), Some(board_stand()));
        assert_eq!(mission.walk_target(STREET), None);
        mission.dismiss();
        assert_eq!(mission.walk_target(HOME), None);
        mission.resume();
        now.position = board_stand();
        mission.observe(&now, 0.);
        mission.route(&now, &map, &people);
        assert_eq!(mission.walk_target(HOME), None);
        now.contract_open = true;
        now.cleared = true;
        mission.observe(&now, 0.);
        mission.route(&now, &map, &people);
        let target = mission.walk_target(HOME).expect("a path beside the desk");
        let distance = target.distance(desk.expect("the operations desk"));
        assert!(distance > 0. && distance <= DESK_RANGE);
        now.position = target;
        mission.observe(&now, 0.);
        assert_eq!(mission.walk_target(HOME), None);
        mission.route(&now, &map, &people);
        assert_eq!(mission.walk_target(HOME), Some(LOBBY));
    }

    #[test]
    fn standing_at_the_objective_clears_the_trail() {
        let (map, people, _) = floor(HOME);
        let mut mission = Mission::default();
        mission.route(&facts(HOME, spawn()), &map, &people);
        mission.route(&facts(HOME, board_stand()), &map, &people);
        assert!(mission.trail().is_none());
        assert_eq!(mission.distance(), "Here");
    }

    #[test]
    fn the_board_stands_in_free_floor_space() {
        let board = board_solid();
        let apart = |other: Aabb2| {
            board.max_x <= other.min_x
                || other.max_x <= board.min_x
                || board.max_z <= other.min_z
                || other.max_z <= board.min_z
        };
        for &(x, z) in DYNAMIC_SLOTS {
            let (min_x, min_z, max_x, max_z) = dynamic_footprint(x, z);
            assert!(
                apart(Aabb2::from_bounds(min_x, min_z, max_x, max_z)),
                "{x} {z}"
            );
        }
        let plan = plan_floor(&Building::load(), HOME).expect("the floor plans");
        for station in &plan.stations {
            let (w, d) = station.kind.footprint();
            let body = colleague_body(station);
            assert!(apart(Aabb2::from_centre(station.x, station.z, w, d)));
            // Leave a full passage behind the board for the front row's chairs.
            let passage = board.expand(2. * AVATAR_RADIUS + 0.2);
            assert!(!passage.contains(body.x, body.z));
            assert!(!passage.contains(station.x, station.z + CHAIR_Z + 0.3));
        }
        // The carpet gap is the main aisle.
        assert!(board.max_x < -2.52);
        assert!(apart(stairwell()));
        for shaft in Shaft::ALL {
            assert!(apart(shaft.cabin().expand(1.)));
        }
        assert!(!reads_board(spawn()));
        assert!(reads_board(board_stand()));
        assert!(!reads_board(BOARD - board_normal()));
        assert!(
            !board
                .expand(AVATAR_RADIUS)
                .contains(board_stand().x, board_stand().y)
        );
    }
}
