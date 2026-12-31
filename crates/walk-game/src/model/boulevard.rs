//! Two independently paced lanes along the B3 windows. Distances are metres.
pub(crate) mod city;
pub(crate) mod panels;
pub(crate) mod shops;
pub(crate) mod vehicle;

pub(crate) const LANES: [f32; 2] = [14.10, 17.];
pub(crate) const SPACING: [f32; 12] = [
    0., 11., 26., 35., 54., 68., 80., 97., 113., 129., 141., 160.,
];
const LOOP: f32 = 176.;
/// The carriageway starts beyond the office slab, which ends at 12.6, and
/// the pavement beyond the kerb: two level surfaces never share an edge.
pub(crate) const ROAD: (f32, f32) = (12.62, 18.285);
pub(crate) const PAVEMENT: (f32, f32) = (18.555, 21.31);
pub(crate) const PAVEMENT_TOP: f32 = 0.11;
/// Lamp standards share the kerb line, in front of the shop canopies.
pub(crate) const LAMP_Z: f32 = 18.61;
pub(crate) const LAMP_XS: [f32; 11] = [-66., -54., -42., -30., -18., -6., 6., 18., 30., 42., 54.];

/// Ease a figure or car in and out at the ends of its run, where it wraps.
fn presence(x: f32, half: f32, ramp: f32) -> f32 {
    let t = ((half - x.abs()) / ramp).clamp(0.001, 1.);
    t * (2. - t)
}

pub(crate) fn car_presence(x: f32) -> f32 {
    presence(x, LOOP * 0.5, 5.)
}

pub(crate) fn walker_presence(x: f32) -> f32 {
    presence(x, 36., 1.4)
}

pub(crate) fn position(lane: usize, offset: f32, seconds: f32) -> f32 {
    let (speed, phase, direction) = if lane == 0 {
        (7.4, 0., 1.)
    } else {
        (9.1, 6., -1.)
    };
    direction * ((seconds * speed + offset + phase).rem_euclid(LOOP) - LOOP * 0.5)
}

// Recess the ground-floor facade under the terrace to leave a covered arcade.
pub(crate) const SHOP_FRONT: f32 = 21.2;
pub(crate) const FOOTPATH: [f32; 2] = [19.08, 20.25];
pub(crate) const WALKERS: [f32; 4] = [0., 18., 36., 51.];

pub(crate) fn stroll(lane: usize, offset: f32, seconds: f32) -> (f32, f32) {
    let (speed, direction) = if lane == 0 { (1.32, 1.) } else { (1.56, -1.) };
    let x = (seconds * speed + offset).rem_euclid(72.) - 36.;
    (direction * x, speed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arcade_walkers_clear_cars_shopfronts_and_each_other() {
        let [near, far] = FOOTPATH;
        assert!(near - 0.5 > LANES[1] + 1.);
        assert!(far - near > 1.);
        assert!(far + 0.5 < SHOP_FRONT);
        for lane in 0..2 {
            let (start, speed) = stroll(lane, 18., 0.);
            let displacement = stroll(lane, 18., 1.).0 - start;
            assert!((displacement.abs() - speed).abs() < 0.001);
            assert_eq!(displacement > 0., lane == 0);
            for t in [0., 9., 53., 3600.] {
                let mut xs = WALKERS.map(|offset| stroll(lane, offset, t).0);
                xs.sort_by(f32::total_cmp);
                assert!(xs.windows(2).all(|pair| pair[1] - pair[0] > 1.));
                assert!(xs[0] + 72. - xs[3] > 1.);
            }
        }
    }

    #[test]
    fn lamps_clear_the_traffic_the_walkers_and_the_canopy() {
        let [near, _] = FOOTPATH;
        assert!(LAMP_Z + 0.06 < near - 0.35);
        const { assert!(LAMP_Z - 0.06 > LANES[1] + 1.) };
        const { assert!(LAMP_Z + 0.06 < 18.7) };
        assert!(ROAD.0 > super::super::layout::SLAB_Z + super::super::layout::SLAB_D);
        assert!(PAVEMENT.0 >= ROAD.1 && near > PAVEMENT.0);
        assert!(PAVEMENT.1 > SHOP_FRONT);
    }

    #[test]
    fn traffic_never_pops_at_the_wrap() {
        for lane in 0..2 {
            let mut last = position(lane, 0., 0.);
            for tick in 1..4000 {
                let x = position(lane, 0., tick as f32 / 60.);
                if (x - last).abs() > 1. {
                    assert!(car_presence(x) < 0.1 && car_presence(last) < 0.1);
                }
                last = x;
            }
        }
        assert_eq!(car_presence(0.), 1.);
        assert_eq!(walker_presence(-20.), 1.);
        assert!(walker_presence(36.) > 0.);
    }

    #[test]
    fn opposing_lanes_clear_the_glass_and_podium() {
        let [near, far] = LANES;
        assert!(near - 1. > super::super::layout::GLASS_Z);
        assert!(far - near > 2.);
        assert!(far + 1. < 35. - 16.3);
        assert!(position(0, 0., 1.) > position(0, 0., 0.));
        assert!(position(1, 0., 1.) < position(1, 0., 0.));
    }

    #[test]
    fn every_car_has_room_even_across_the_wrap() {
        for lane in 0..LANES.len() {
            for seconds in [0., 1.2, 9.7, 45., 3600.] {
                let mut xs = SPACING.map(|offset| position(lane, offset, seconds));
                xs.sort_by(f32::total_cmp);
                assert!(xs.windows(2).all(|pair| pair[1] - pair[0] > 8.));
                assert!(xs[0] + LOOP - xs[xs.len() - 1] > 8.);
            }
        }
    }
}
