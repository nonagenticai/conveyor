//! East stairwell geometry shared by the canonical simulation and the game.

#![no_std]

use core::ops::RangeInclusive;

/// The building graph, including the floor codes and the links between them.
pub const BUILDING_JSON: &str = include_str!("../../data/building.json");

pub const STAIR_LEFT: f32 = 8.9;
pub const STAIR_RIGHT: f32 = 12.1;
pub const STAIR_BOTTOM: f32 = 1.65;
pub const STAIR_TOP: f32 = 7.25;
pub const STOREY_HEIGHT: f32 = 3.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouth {
    Lower,
    Upper,
}

/// The lateral limits for a body's centre on the flight.
pub fn rails(radius: f32) -> RangeInclusive<f32> {
    STAIR_LEFT + radius..=STAIR_RIGHT - radius
}

/// Which mouth the movement segment enters through, if the body fits at the crossing.
pub fn entry_mouth(from: [f32; 2], to: [f32; 2], radius: f32) -> Option<Mouth> {
    let (mouth, mouth_z) = if from[1] <= STAIR_BOTTOM && to[1] > STAIR_BOTTOM {
        (Mouth::Lower, STAIR_BOTTOM)
    } else if from[1] >= STAIR_TOP && to[1] < STAIR_TOP {
        (Mouth::Upper, STAIR_TOP)
    } else {
        return None;
    };
    let fraction = (mouth_z - from[1]) / (to[1] - from[1]);
    let crossing_x = from[0] + (to[0] - from[0]) * fraction;
    rails(radius).contains(&crossing_x).then_some(mouth)
}

/// Which landing the body has reached along the flight.
pub fn landing(z: f32) -> Option<Mouth> {
    if z <= STAIR_BOTTOM {
        Some(Mouth::Lower)
    } else if z >= STAIR_TOP {
        Some(Mouth::Upper)
    } else {
        None
    }
}

/// The fraction of a storey's rise above the lower landing.
pub fn rise_fraction(z: f32) -> f32 {
    ((z - STAIR_BOTTOM) / (STAIR_TOP - STAIR_BOTTOM)).clamp(0.0, 1.0)
}
