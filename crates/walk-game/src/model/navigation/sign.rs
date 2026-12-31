//! A single sign for the next maneuver, measured along the actual walking leg.
use super::{Bend, Directions, Turn};
use bevy_math::Vec2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Symbol {
    Turn(Turn),
    Lift,
    Pin,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sign {
    pub point: Vec2,
    pub symbol: Symbol,
}

/// Keep the floor arrow when approaching the corner. A vertical sign directly
/// above the walker would disappear behind the top edge of the viewport.
pub(crate) fn next(route: Directions, end: Vec2, to_lift: bool) -> Option<Sign> {
    let (distance, sign) = match route.bend {
        Some(Bend {
            point,
            turn,
            distance,
            ..
        }) if point.distance(end) > 0.85 => (
            distance,
            Sign {
                point,
                symbol: Symbol::Turn(turn),
            },
        ),
        _ => (
            route.remaining,
            Sign {
                point: end,
                symbol: if to_lift { Symbol::Lift } else { Symbol::Pin },
            },
        ),
    };
    (1.25..=10.).contains(&distance).then_some(sign)
}

/// Settle the arrival ring onto the target as the final metres run out.
/// Reduced motion removes the time-based pulse even when the walker stops.
pub(crate) fn ring_size(remaining: f32, phase: Option<f32>) -> f32 {
    let approach = (remaining / 2.5).clamp(0., 1.);
    0.64 + approach * (0.32 + phase.map_or(0., |p| 0.055 * p.sin()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::navigation::ClickWalk;

    #[test]
    fn signs_follow_the_first_corner_then_the_specific_destination() {
        let corner = Vec2::new(0., -4.);
        let end = Vec2::new(3., -4.);
        let mut walk = ClickWalk {
            route: Some((3, [corner, end].into())),
            ..Default::default()
        };
        let sign = |origin, lift| next(walk.directions(3, origin).unwrap(), end, lift);
        let turn = sign(Vec2::ZERO, true).unwrap();
        assert_eq!(turn.point, corner);
        assert_eq!(turn.symbol, Symbol::Turn(Turn::Right));
        // No premature destination sign over a wall or on top of the player.
        assert!(sign(corner + Vec2::Y, true).is_none());
        assert!(sign(Vec2::Y * 7., true).is_none());
        assert_eq!(sign(corner, true).unwrap().symbol, Symbol::Lift);
        let pin = sign(corner, false).unwrap();
        assert_eq!(pin.point, end);
        assert_eq!(pin.symbol, Symbol::Pin);
        assert!(walk.directions(4, corner).is_none());
        walk.cancel();
        assert!(walk.directions(3, corner).is_none());
    }

    #[test]
    fn ring_is_steady_at_arrival_and_tapers_without_a_clock() {
        assert_eq!(ring_size(0., Some(1.)), ring_size(0., None));
        assert_eq!(ring_size(12., None), ring_size(2.5, None));
        assert!(ring_size(2., None) > ring_size(1., None));
        assert!(ring_size(1., None) > ring_size(0., None));
    }
}
