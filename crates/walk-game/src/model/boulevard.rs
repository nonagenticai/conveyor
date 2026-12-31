//! Two independently paced lanes along the B3 windows. Distances are metres.
pub(crate) const LANES: [f32; 2] = [14.10, 17.];
pub(crate) const SPACING: [f32; 8] = [0., 11., 26., 35., 54., 68., 80., 97.];
const LOOP: f32 = 112.;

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
