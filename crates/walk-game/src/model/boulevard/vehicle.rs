//! A car modelled along +X. The body is lofted through cross-sections, and
//! the side windows are open so the seats and driver show inside the cabin.

use super::panels::{Paint, Panels, paint};
use bevy_math::Vec3;
use std::f32::consts::TAU;

const TYRE: Vec3 = Vec3::new(0.012, 0.013, 0.018);
const TRIM: Vec3 = Vec3::new(0.03, 0.033, 0.042);
const CHROME: Vec3 = Vec3::new(0.42, 0.45, 0.50);

/// Cars turn round between lanes, so shade by height alone, never by bearing.
fn sky(normal: Vec3) -> f32 {
    0.40 + 0.52 * (normal.normalize_or_zero().y * 0.5 + 0.5)
}

/// Station, shoulder height and half width from the tail to the nose.
const LOFT: [(f32, f32, f32); 12] = [
    (-2.24, 0.70, 0.70),
    (-2.14, 0.86, 0.82),
    (-1.80, 0.92, 0.885),
    (-1.20, 0.92, 0.905),
    (-0.30, 0.905, 0.91),
    (0.55, 0.895, 0.91),
    (1.02, 0.885, 0.905),
    (1.42, 0.835, 0.895),
    (1.80, 0.765, 0.87),
    (2.06, 0.70, 0.82),
    (2.20, 0.625, 0.74),
    (2.25, 0.54, 0.66),
];
const SILL: f32 = 0.27;

struct Body {
    panels: Panels,
}

impl Body {
    /// Shade a panel from its own slope, looking outwards from the middle.
    fn skin(&mut self, corners: [Vec3; 4], color: Vec3) {
        let mut normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        let middle = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
        if normal.dot(middle - Vec3::new(middle.x * 0.8, 0.45, 0.)) < 0. {
            normal = -normal;
        }
        self.panels.quad(corners, [paint(color * sky(normal)); 4]);
    }

    fn part(&mut self, centre: [f32; 3], size: [f32; 3], color: Vec3) {
        self.panels
            .shaded(Vec3::from_array(centre), Vec3::from_array(size), |n, _| {
                color * sky(n)
            });
    }

    fn lamp(&mut self, centre: [f32; 3], size: [f32; 3], color: Paint) {
        self.panels
            .block(Vec3::from_array(centre), Vec3::from_array(size), color);
    }

    fn wheel(&mut self, x: f32, side: f32) {
        let centre = Vec3::new(x, 0.325, side * 0.925);
        let rim = |i: usize, r: f32| {
            let (sin, cos) = (i as f32 * TAU / 20.).sin_cos();
            centre + Vec3::new(cos, sin, 0.) * r
        };
        let tread = Vec3::Z * side * 0.22;
        for i in 0..20 {
            let j = i + 1;
            let inside = Vec3::Z * side * 0.012;
            // The arch is a dark opening in the body behind the tyre.
            let arch = |i| {
                let p = rim(i, 0.40) - inside;
                p.with_y(p.y.max(0.02))
            };
            self.panels.quad(
                [centre - inside, arch(i), arch(j), centre - inside],
                [paint(TYRE * 0.4); 4],
            );
            self.panels.quad(
                [
                    rim(i, 0.325),
                    rim(j, 0.325),
                    rim(j, 0.325) - tread,
                    rim(i, 0.325) - tread,
                ],
                [paint(TYRE); 4],
            );
            self.panels.quad(
                [rim(i, 0.325), rim(j, 0.325), rim(j, 0.215), rim(i, 0.215)],
                [paint(TYRE * 2.); 4],
            );
            // Five spokes over a dark brake.
            let metal = if i % 4 < 2 { CHROME } else { TRIM };
            self.panels.quad(
                [rim(i, 0.215), rim(j, 0.215), rim(j, 0.04), rim(i, 0.04)],
                [metal, metal, metal * 0.6, metal * 0.6].map(paint),
            );
        }
    }
}

pub(crate) fn build(color: [f32; 3], wagon: bool, lights: bool) -> Panels {
    let color = Vec3::from_array(color);
    let mut body = Body {
        panels: Panels::default(),
    };
    for pair in LOFT.windows(2) {
        let [(x, y, w), (u, v, d)] = [pair[0], pair[1]];
        // Bonnet and boot fall away from a crown along the middle.
        let crown = 0.035;
        for side in [-1., 1.] {
            body.skin(
                [
                    Vec3::new(x, y + crown, 0.),
                    Vec3::new(x, y, side * w * 0.9),
                    Vec3::new(u, v, side * d * 0.9),
                    Vec3::new(u, v + crown, 0.),
                ],
                color,
            );
            // Down the flank: rounded shoulder, crease, lower door, sill.
            let rows = |y: f32, w: f32| {
                [
                    (y, w * 0.9),
                    (y - 0.055, w * 0.985),
                    (y * 0.72, w),
                    (0.46, w * 0.985),
                    (SILL, w * 0.93),
                ]
            };
            let (near, far) = (rows(y, w), rows(v, d));
            for row in 0..4 {
                let gain = [1., 1., 0.84, 0.5][row];
                body.skin(
                    [
                        Vec3::new(x, near[row].0, side * near[row].1),
                        Vec3::new(u, far[row].0, side * far[row].1),
                        Vec3::new(u, far[row + 1].0, side * far[row + 1].1),
                        Vec3::new(x, near[row + 1].0, side * near[row + 1].1),
                    ],
                    color * gain,
                );
            }
        }
    }
    let ((tail, _, tail_w), (nose, _, nose_w)) = (LOFT[0], LOFT[LOFT.len() - 1]);
    for (x, w, top) in [(tail, tail_w, 0.73), (nose, nose_w, 0.57)] {
        body.skin(
            [
                Vec3::new(x, SILL, -w),
                Vec3::new(x, SILL, w),
                Vec3::new(x, top, w * 0.9),
                Vec3::new(x, top, -w * 0.9),
            ],
            color * 0.7,
        );
    }
    body.part([0., 0.23, 0.], [4.3, 0.1, 1.64], TRIM);

    // The cabin. Each side is described by its beltline and its roofline.
    let roof = if wagon { 1.50 } else { 1.41 };
    let (rear_foot, rear_head) = if wagon {
        (-2.02, -1.72)
    } else {
        (-1.66, -0.84)
    };
    let (front_foot, front_head) = (1.06, 0.30);
    let (belt_w, roof_w) = (0.80, 0.61);
    let foot = |x: f32, side: f32| Vec3::new(x, 0.90, side * belt_w);
    let head = |x: f32, side: f32| Vec3::new(x, roof - 0.05, side * roof_w);
    for side in [-1., 1.] {
        let pillars: &[(f32, f32, f32)] = &[
            (front_foot, front_head, -0.07),
            (-0.28, -0.24, -0.09),
            (
                rear_foot + if wagon { 0.78 } else { 0.56 },
                rear_head + 0.10,
                -0.08,
            ),
            (rear_foot, rear_head, if wagon { 0.10 } else { 0.26 }),
        ];
        for &(low, high, width) in pillars {
            body.skin(
                [
                    foot(low, side),
                    foot(low + width, side),
                    head(high + width * 0.8, side),
                    head(high, side),
                ],
                color * 0.8,
            );
        }
        // Roof rail, then the curve over to the panel.
        body.skin(
            [
                head(front_head, side),
                head(rear_head, side),
                Vec3::new(rear_head + 0.05, roof, side * roof_w * 0.82),
                Vec3::new(front_head - 0.05, roof, side * roof_w * 0.82),
            ],
            color,
        );
        body.skin(
            [
                Vec3::new(front_head - 0.05, roof, side * roof_w * 0.82),
                Vec3::new(rear_head + 0.05, roof, side * roof_w * 0.82),
                Vec3::new(rear_head + 0.05, roof + 0.025, 0.),
                Vec3::new(front_head - 0.05, roof + 0.025, 0.),
            ],
            color,
        );
        // Chrome along the belt, door shuts, a handle to each door.
        body.part(
            [(front_foot + rear_foot) * 0.5, 0.905, side * 0.825],
            [front_foot - rear_foot, 0.018, 0.03],
            CHROME,
        );
        for x in [0.82, -0.26, -1.18] {
            body.part([x, 0.63, side * 0.908], [0.012, 0.44, 0.012], TRIM);
        }
        for x in [-0.08, -1.0] {
            body.part([x, 0.765, side * 0.918], [0.17, 0.028, 0.03], CHROME);
        }
        body.part([0.80, 0.98, side * 0.92], [0.13, 0.11, 0.2], color);
    }
    // Windscreens reflect the sky at the top and the dashboard lower down.
    for (low, high) in [(front_foot, front_head), (rear_foot, rear_head)] {
        let (dark, pale) = (Vec3::new(0.03, 0.045, 0.06), Vec3::new(0.24, 0.29, 0.36));
        body.panels.quad(
            [
                foot(low, -1.),
                foot(low, 1.),
                head(high, 1.),
                head(high, -1.),
            ],
            [dark, dark, pale, pale].map(paint),
        );
    }
    let hide = Vec3::new(0.10, 0.075, 0.06);
    for (x, places) in [(0.02_f32, [-0.36_f32, 0.36]), (-0.92, [-0.36, 0.36])] {
        for z in places {
            body.part([x, 1.0, z], [0.13, 0.30, 0.46], hide);
            body.part([x - 0.02, 1.2, z], [0.09, 0.13, 0.25], hide);
        }
    }
    body.part([0.74, 0.94, 0.], [0.3, 0.09, 1.34], TRIM);
    if lights {
        // Driver: shoulders, head and hair.
        body.part(
            [0.13, 1.0, -0.36],
            [0.2, 0.24, 0.4],
            Vec3::new(0.08, 0.11, 0.16),
        );
        body.part(
            [0.14, 1.215, -0.36],
            [0.17, 0.2, 0.15],
            Vec3::new(0.42, 0.27, 0.19),
        );
        body.part(
            [0.11, 1.30, -0.36],
            [0.19, 0.07, 0.17],
            Vec3::new(0.05, 0.035, 0.03),
        );
    }
    let (front, tail_lamp): (Paint, Paint) = if lights {
        ([9., 8., 6., 1.], [5., 0.03, 0.01, 1.])
    } else {
        ([0.62, 0.64, 0.66, 1.], [0.30, 0.02, 0.016, 1.])
    };
    body.part([2.245, 0.43, 0.], [0.04, 0.16, 0.92], TRIM);
    for side in [-1., 1.] {
        body.lamp([2.16, 0.60, side * 0.60], [0.13, 0.062, 0.30], front);
        body.lamp([-2.215, 0.715, side * 0.52], [0.06, 0.075, 0.32], tail_lamp);
        for x in [-1.40, 1.42] {
            body.wheel(x, side);
        }
    }
    for x in [-2.255, 2.27] {
        body.lamp([x, 0.45, 0.], [0.012, 0.11, 0.46], [0.55, 0.53, 0.42, 1.]);
    }
    body.panels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cars_fit_their_lane_and_touch_the_road() {
        for wagon in [false, true] {
            let car = build([0.4, 0.1, 0.1], wagon, true);
            let extent = |axis: usize| {
                car.points
                    .iter()
                    .map(|p| p[axis])
                    .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)))
            };
            assert!(extent(1).0.abs() < 0.001);
            assert!(extent(1).1 < 1.56);
            assert!(extent(0).1 < 2.3 && extent(0).0 > -2.3);
            assert!(extent(2).1 < 1.05 && extent(2).0 > -1.05);
            assert!(car.points.len() < 6_000, "{}", car.points.len());
        }
    }

    #[test]
    fn parked_cars_have_their_lights_off() {
        let peak = |lights| {
            build([0.3; 3], false, lights)
                .colors
                .iter()
                .map(|c| c[0])
                .fold(0., f32::max)
        };
        assert!(peak(true) > 5.);
        assert!(peak(false) < 1.);
    }
}
