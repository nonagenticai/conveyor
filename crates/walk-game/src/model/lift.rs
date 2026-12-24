//! The lift cars' physical controls and fixed-step progression. Each [`Lift`] belongs to one
//! [`Shaft`]: the main lift serves all nine floors, the Kata tower lift serves its own stops.

use super::traversal::{Shaft, floor_base};

const DOOR_TIME: f32 = 0.65;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LiftPhase {
    #[default]
    Closed,
    Calling,
    Opening,
    Open,
    Closing,
    Riding,
}

impl LiftPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Closed => "closed",
            Self::Calling => "calling",
            Self::Opening => "opening",
            Self::Open => "open",
            Self::Closing => "closing",
            Self::Riding => "riding",
        }
    }
}

#[derive(Debug)]
pub struct Lift {
    /// Which shaft this car rides in.
    pub shaft: Shaft,
    pub phase: LiftPhase,
    pub target: u32,
    pub doors: f32,
    pub car_offset: f32,
    elapsed: f32,
}

impl Default for Lift {
    fn default() -> Self {
        Self::for_shaft(Shaft::Main)
    }
}

impl Lift {
    /// A closed car in the given shaft.
    pub fn for_shaft(shaft: Shaft) -> Self {
        Self {
            shaft,
            phase: LiftPhase::Closed,
            target: shaft.stops().first().copied().unwrap_or(0),
            doors: 0.0,
            car_offset: 0.0,
            elapsed: 0.0,
        }
    }

    /// Whether this car stops at `floor`.
    pub fn serves(&self, floor: u32) -> bool {
        self.shaft.serves(floor)
    }

    pub fn locks_movement(&self) -> bool {
        self.phase == LiftPhase::Riding
    }

    pub fn in_use(&self, x: f32, z: f32) -> bool {
        self.phase != LiftPhase::Closed && self.shaft.inside_lift(x, z)
    }

    pub fn can_select_floor(&self, x: f32, z: f32) -> bool {
        self.phase == LiftPhase::Open
            && self.shaft.inside_lift(x, z)
            && !self.shaft.in_doorway(x, z)
    }

    /// Begin a ride selected in the cabin. The simulation owns both the choice and departure.
    pub fn ride_to(&mut self, floor: u32, target: u32, x: f32, z: f32) {
        if self.shaft.serves(target) && target != floor && self.can_select_floor(x, z) {
            self.target = target;
            self.use_lift(floor, x, z);
        }
    }

    /// Step the selected stop through this shaft's served floors, skipping the current one.
    pub fn choose_floor(&mut self, current: u32, delta: i32) {
        let stops = self.shaft.stops();
        let Some(index) = stops.iter().position(|&stop| stop == self.target) else {
            return;
        };
        let mut next = index as i32 + delta;
        if let Some(&stop) = stops.get(next as usize)
            && stop == current
        {
            next += delta;
        }
        if let Some(&stop) = stops.get(next as usize) {
            self.target = stop;
        }
    }

    /// Call the car from the lobby, or close the doors on a chosen stop.
    pub fn use_lift(&mut self, floor: u32, x: f32, z: f32) {
        match self.phase {
            LiftPhase::Closed if self.shaft.near_lift(x, z) => {
                let stops = self.shaft.stops();
                self.target = stops
                    .iter()
                    .copied()
                    .find(|&stop| stop > floor)
                    .or_else(|| stops.iter().copied().rev().find(|&stop| stop < floor))
                    .unwrap_or(floor);
                self.phase = LiftPhase::Calling;
                self.elapsed = 0.0;
            }
            LiftPhase::Open if self.shaft.inside_lift(x, z) && self.target != floor => {
                self.phase = LiftPhase::Closing;
                self.elapsed = 0.0;
            }
            _ => {}
        }
    }

    /// Advance one simulation tick and return the destination when the car arrives.
    pub fn tick(&mut self, floor: u32, x: f32, z: f32, fixed_dt: f32) -> Option<u32> {
        match self.phase {
            LiftPhase::Closed | LiftPhase::Open => {}
            LiftPhase::Calling => {
                self.elapsed += fixed_dt;
                if self.elapsed >= 0.55 {
                    self.phase = LiftPhase::Opening;
                }
            }
            LiftPhase::Opening => {
                self.doors = (self.doors + fixed_dt / DOOR_TIME).min(1.0);
                if self.doors >= 1.0 {
                    self.phase = LiftPhase::Open;
                }
            }
            LiftPhase::Closing => {
                if self.shaft.in_doorway(x, z) || !self.shaft.inside_lift(x, z) {
                    self.phase = LiftPhase::Opening;
                    return None;
                }
                self.doors = (self.doors - fixed_dt / DOOR_TIME).max(0.0);
                if self.doors <= 0.0 {
                    self.phase = LiftPhase::Riding;
                    self.elapsed = 0.0;
                }
            }
            LiftPhase::Riding => {
                let target = self.target;
                let distance = floor_base(target) - floor_base(floor);
                let duration = 1.1 + 0.48 * target.abs_diff(floor) as f32;
                self.elapsed += fixed_dt;
                let t = (self.elapsed / duration).min(1.0);
                if t >= 1.0 {
                    self.car_offset = 0.0;
                    self.phase = LiftPhase::Opening;
                    self.target = floor;
                    return Some(target);
                }
                self.car_offset = distance * t * t * (3.0 - 2.0 * t);
            }
        }
        None
    }
}

/// Both cars of the building: the main lift and the Kata tower lift.
#[derive(Debug)]
pub struct Lifts {
    pub main: Lift,
    pub kata: Lift,
}

impl Default for Lifts {
    fn default() -> Self {
        Self::new()
    }
}

impl Lifts {
    pub fn new() -> Self {
        Self {
            main: Lift::default(),
            kata: Lift::for_shaft(Shaft::Kata),
        }
    }

    pub fn get(&self, shaft: Shaft) -> &Lift {
        match shaft {
            Shaft::Main => &self.main,
            Shaft::Kata => &self.kata,
        }
    }

    pub fn get_mut(&mut self, shaft: Shaft) -> &mut Lift {
        match shaft {
            Shaft::Main => &mut self.main,
            Shaft::Kata => &mut self.kata,
        }
    }

    /// Whether either car is riding between floors (the avatar is locked inside it).
    pub fn locks_movement(&self) -> bool {
        self.main.locks_movement() || self.kata.locks_movement()
    }

    /// Whether either car is occupied at `(x, z)`.
    pub fn in_use(&self, x: f32, z: f32) -> bool {
        self.main.in_use(x, z) || self.kata.in_use(x, z)
    }

    /// The shaft a call or press at `(x, z)` addresses: the car in use or near the body.
    pub fn addressed(&self, x: f32, z: f32) -> Option<Shaft> {
        if self.main.in_use(x, z) {
            return Some(Shaft::Main);
        }
        if self.kata.in_use(x, z) {
            return Some(Shaft::Kata);
        }
        if Shaft::Main.near_lift(x, z) {
            return Some(Shaft::Main);
        }
        if Shaft::Kata.near_lift(x, z) {
            return Some(Shaft::Kata);
        }
        None
    }

    /// Advance both cars one fixed tick and return the arrival target, if one arrived.
    pub fn tick(&mut self, floor: u32, x: f32, z: f32, fixed_dt: f32) -> Option<u32> {
        let main = self.main.tick(floor, x, z, fixed_dt);
        let kata = self.kata.tick(floor, x, z, fixed_dt);
        main.or(kata)
    }

    /// The riding car's cabin offset, when one is moving the avatar.
    pub fn car_offset(&self) -> f32 {
        if self.main.locks_movement() {
            self.main.car_offset
        } else if self.kata.locks_movement() {
            self.kata.car_offset
        } else {
            0.0
        }
    }

    /// The doors of the car the camera or body at `(x, z)` stands in, for a single-lift check.
    pub fn doors_at(&self, x: f32, z: f32) -> f32 {
        match self.addressed(x, z) {
            Some(shaft) => self.get(shaft).doors,
            None => 0.0,
        }
    }
}

/// Whether `(x, z)` stands in a shaft's cabin or the lobby directly before its doors.
pub fn near_lift_for(shaft: Shaft, x: f32, z: f32) -> bool {
    shaft.near_lift(x, z)
}

/// Whether `(x, z)` is near the main lift (kept for the single-lift callers).
pub fn near_lift(x: f32, z: f32) -> bool {
    Shaft::Main.near_lift(x, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::traversal::{KATA_LIFT_X, KATA_STOPS};

    const STEP: f32 = 1.0 / 60.0;

    fn tick_until(lift: &mut Lift, floor: u32, x: f32, z: f32, done: impl Fn(&Lift) -> bool) {
        for _ in 0..1200 {
            if done(lift) {
                return;
            }
            lift.tick(floor, x, z, STEP);
        }
        panic!(
            "the lift did not reach the expected phase: {:?}",
            lift.phase
        );
    }

    #[test]
    fn the_kata_car_stops_only_at_its_tower_stops_and_has_its_own_door() {
        let mut kata = Lift::for_shaft(Shaft::Kata);
        assert_eq!(kata.shaft, Shaft::Kata);
        assert!(
            kata.serves(2) && kata.serves(3) && kata.serves(6) && kata.serves(7) && kata.serves(8)
        );
        assert!(!kata.serves(0) && !kata.serves(5));
        let lobby = (KATA_LIFT_X, Shaft::Kata.door() + 0.5);
        // A call far from the Kata shaft is ignored, and the main lobby does not call it.
        kata.use_lift(2, 0.0, lobby.1);
        assert_eq!(kata.phase, LiftPhase::Closed);
        kata.use_lift(2, crate::model::traversal::LIFT_X, lobby.1);
        assert_eq!(kata.phase, LiftPhase::Closed);
        kata.use_lift(2, lobby.0, lobby.1);
        assert_eq!(kata.phase, LiftPhase::Calling);
        tick_until(&mut kata, 2, lobby.0, lobby.1, |lift| {
            lift.phase == LiftPhase::Open && lift.doors >= 1.0
        });
        // The car opens at its next served stop (T1); a floor it does not serve is refused.
        assert_eq!(kata.target, 3);
        let cabin = (KATA_LIFT_X, Shaft::Kata.door() - 1.2);
        let before = kata.target;
        kata.ride_to(2, 5, cabin.0, cabin.1);
        assert_eq!(kata.target, before);
        assert_eq!(kata.phase, LiftPhase::Open);
        kata.ride_to(2, 7, cabin.0, cabin.1);
        assert_eq!(kata.phase, LiftPhase::Closing);
        let arrived = (0..1200).find_map(|_| kata.tick(2, cabin.0, cabin.1, STEP));
        assert_eq!(arrived, Some(7));
        assert_eq!(kata.target, 2);
        assert_eq!(kata.phase, LiftPhase::Opening);
        // The served-floor cycle skips the floors the tower car never stops at.
        let mut stepper = Lift::for_shaft(Shaft::Kata);
        stepper.target = 6;
        stepper.choose_floor(6, -1);
        assert_eq!(stepper.target, 3);
        stepper.choose_floor(6, 1);
        assert_eq!(stepper.target, 7);
        stepper.choose_floor(6, 1);
        assert_eq!(stepper.target, 8);
        stepper.choose_floor(6, 1);
        assert_eq!(stepper.target, 8);
    }

    #[test]
    fn both_cars_hold_independent_phase_target_and_door_state() {
        let mut lifts = Lifts::default();
        let main_lobby = (crate::model::traversal::LIFT_X, Shaft::Main.door() + 0.5);
        let kata_lobby = (KATA_LIFT_X, Shaft::Kata.door() + 0.5);
        lifts.main.use_lift(5, main_lobby.0, main_lobby.1);
        assert_eq!(lifts.main.phase, LiftPhase::Calling);
        assert_eq!(lifts.kata.phase, LiftPhase::Closed);
        for _ in 0..90 {
            lifts.main.tick(5, main_lobby.0, main_lobby.1, STEP);
        }
        assert_eq!(lifts.main.phase, LiftPhase::Open);
        assert_eq!(lifts.kata.phase, LiftPhase::Closed);
        assert_eq!(lifts.kata.doors, 0.0);
        lifts.kata.use_lift(2, kata_lobby.0, kata_lobby.1);
        for _ in 0..90 {
            lifts.kata.tick(2, kata_lobby.0, kata_lobby.1, STEP);
        }
        assert_eq!(lifts.kata.phase, LiftPhase::Open);
        assert_eq!(lifts.main.phase, LiftPhase::Open);
        assert!(!lifts.locks_movement());
        assert_eq!(
            lifts.addressed(kata_lobby.0, kata_lobby.1),
            Some(Shaft::Kata)
        );
        assert_eq!(
            lifts.addressed(main_lobby.0, main_lobby.1),
            Some(Shaft::Main)
        );
        assert_eq!(lifts.addressed(-3.0, 4.2), None);
        assert_eq!(lifts.doors_at(kata_lobby.0, 4.0), lifts.kata.doors);
        assert_eq!(lifts.doors_at(main_lobby.0, 4.0), lifts.main.doors);
    }

    #[test]
    fn the_kata_car_rides_between_its_stops_and_arrives_with_its_own_offset() {
        let mut lifts = Lifts::default();
        let cabin = (KATA_LIFT_X, Shaft::Kata.door() - 1.2);
        lifts
            .kata
            .use_lift(6, KATA_LIFT_X, Shaft::Kata.door() + 0.4);
        for _ in 0..90 {
            lifts.kata.tick(6, cabin.0, cabin.1, STEP);
        }
        assert_eq!(lifts.kata.phase, LiftPhase::Open);
        lifts.kata.ride_to(6, 8, cabin.0, cabin.1);
        assert_eq!(lifts.kata.phase, LiftPhase::Closing);
        let mut max_offset = 0.0_f32;
        let mut arrived = None;
        for _ in 0..1200 {
            if let Some(target) = lifts.tick(6, cabin.0, cabin.1, STEP) {
                arrived = Some(target);
                break;
            }
            max_offset = max_offset.max(lifts.car_offset());
        }
        assert_eq!(arrived, Some(8));
        assert!(max_offset.abs() > 1.0);
        assert_eq!(lifts.main.phase, LiftPhase::Closed);
        assert_eq!(lifts.main.car_offset, 0.0);
        assert_eq!(lifts.kata.target, 6);
        assert!(KATA_STOPS.contains(&8));
    }

    #[test]
    fn the_press_resolver_addresses_each_shaft_and_ignores_unserved_stops() {
        use crate::model::simulation::{Press, PressOutcome};
        let mut lifts = Lifts::default();
        let kata_lobby = (KATA_LIFT_X, Shaft::Kata.door() + 0.5);
        let mut main = Lift::default();
        let mut kata = Lift::for_shaft(Shaft::Kata);
        // Far from both shafts, Interact inspects the room.
        assert!(matches!(
            Press::Interact.apply_cars(&mut main, &mut kata, 2, -3.0, 4.2),
            PressOutcome::InspectRoom
        ));
        assert!(matches!(
            Press::Interact.apply_cars(&mut main, &mut kata, 2, kata_lobby.0, kata_lobby.1),
            PressOutcome::Handled
        ));
        assert_eq!(main.phase, LiftPhase::Closed);
        assert_eq!(kata.phase, LiftPhase::Calling);
        // The flat keys step floors only when neither car is in use.
        assert!(matches!(
            Press::Floor(1).apply_cars(&mut main, &mut kata, 2, -3.0, 4.2),
            PressOutcome::ChangeFloor(3)
        ));
        assert!(matches!(
            Press::Floor(1).apply_cars(&mut main, &mut kata, 2, kata_lobby.0, kata_lobby.1),
            PressOutcome::ChangeFloor(3)
        ));
        assert_eq!(
            kata.target, 3,
            "the Kata car's first served stop above T2 is T1"
        );
    }
}
