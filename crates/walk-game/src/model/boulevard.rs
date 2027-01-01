//! Two independently paced lanes along the B3 windows. Distances are metres.
pub(crate) mod city;
pub(crate) mod panels;
pub(crate) mod shops;
pub(crate) mod vehicle;

pub(crate) const LANES: [f32; 2] = [14.10, 17.];
/// The same irregular rhythm of gaps spread over the 300 m carriageway
/// `shops::road` draws, so the run fills the whole street and wraps only at
/// its ends rather than rescaling cars while they are still on the road.
pub(crate) const SPACING: [f32; 12] = [
    0., 18.75, 44.32, 59.66, 92.05, 115.91, 136.36, 165.34, 192.61, 219.90, 240.34, 272.73,
];
const LOOP: f32 = 300.;
/// The carriageway starts beyond the office slab, which ends at 12.6, and
/// the pavement beyond the kerb: two level surfaces never share an edge.
pub(crate) const ROAD: (f32, f32) = (12.62, 18.285);
pub(crate) const PAVEMENT: (f32, f32) = (18.555, 21.31);
pub(crate) const PAVEMENT_TOP: f32 = 0.11;
/// Lamp standards share the kerb line, in front of the shop canopies.
pub(crate) const LAMP_Z: f32 = 18.61;
pub(crate) const LAMP_XS: [f32; 11] = [-66., -54., -42., -30., -18., -6., 6., 18., 30., 42., 54.];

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
/// Walkers keep to the tiled paving `shops::road` draws from -100 to 100, so
/// their wrap happens at the ends of the drawn pavement instead of scaling
/// them down in front of the arcade.
const WALK_LOOP: f32 = 200.;
pub(crate) const WALKERS: [f32; 4] = [0., 50., 100., 150.];

pub(crate) fn stroll(lane: usize, offset: f32, seconds: f32) -> (f32, f32) {
    let (speed, direction) = if lane == 0 { (1.32, 1.) } else { (1.56, -1.) };
    let x = (seconds * speed + offset).rem_euclid(WALK_LOOP) - WALK_LOOP * 0.5;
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
                assert!(xs[0] + WALK_LOOP - xs[3] > 1.);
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
        // The loop spans the carriageway `shops::road` draws (-150..150): the
        // wrap sits at the ends of the drawn street and cars keep their full
        // size all the way across the open road.
        assert_eq!(LOOP * 0.5, 150.);
        for lane in 0..2 {
            let mut last = position(lane, 0., 0.);
            let mut wraps = 0;
            for tick in 1..8000 {
                let x = position(lane, 0., tick as f32 / 60.);
                if (x - last).abs() > 1. {
                    assert!(last.abs() > LOOP * 0.5 - 1., "{last} -> {x}");
                    assert!(x.abs() > LOOP * 0.5 - 1., "{last} -> {x}");
                    wraps += 1;
                }
                last = x;
            }
            assert!(wraps > 0);
        }
    }

    #[test]
    fn walkers_wrap_at_the_ends_of_the_paved_street() {
        // The loop spans the tiled paving (-100..100): walkers do not shrink
        // in front of the arcade, and the wrap is at the paving's ends.
        assert_eq!(WALK_LOOP * 0.5, 100.);
        for lane in 0..2 {
            let mut last = stroll(lane, 0., 0.).0;
            let mut wraps = 0;
            for tick in 1..12000 {
                let x = stroll(lane, 0., tick as f32 / 60.).0;
                if (x - last).abs() > 0.5 {
                    assert!(last.abs() > WALK_LOOP * 0.5 - 0.5, "{last} -> {x}");
                    assert!(x.abs() > WALK_LOOP * 0.5 - 0.5, "{last} -> {x}");
                    wraps += 1;
                }
                last = x;
            }
            assert!(wraps > 0);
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

    /// The widest a seven-bit column can be: four separate runs. Bounds the
    /// arcade lettering for any glyph font, including the monitor font the
    /// wasm build passes in.
    fn full_column(_: u8) -> [u8; 5] {
        [0b101_0101; 5]
    }

    #[test]
    fn the_boulevard_meshes_stay_within_their_vertex_budget() {
        // Counts measured from the builders. With the four-run glyph the
        // arcade's four meshes total 65_232 vertices (21_744 triangles); the
        // shipped monitor font draws 650 lettering quads, so the real arcade
        // is 59_892 vertices (19_964 triangles). Each shared car variant is
        // 3_900 vertices (1_300 triangles) lit and 3_792 (1_264) unlit. This
        // bounds vertex work only; frame time on a phone needs a device run.
        let arcade = shops::build(full_column);
        let total = arcade.shell.points.len()
            + arcade.rooms.points.len()
            + arcade.glow.points.len()
            + arcade.glints.points.len();
        assert!(total <= 65_232, "{total}");
        assert!(total / 3 <= 21_744);
        for wagon in [false, true] {
            for lights in [false, true] {
                let car = vehicle::build([0.4, 0.1, 0.1], wagon, lights);
                let peak = if lights { 3_900 } else { 3_792 };
                assert!(car.points.len() <= peak, "{}", car.points.len());
                assert!(car.points.len() / 3 <= peak / 3);
            }
        }
    }
}
