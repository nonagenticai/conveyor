//! The district across the street: towers, the ground they stand on and the
//! bay behind them. Everything is static, so the shapes are plain data here
//! and the renderer uploads them once. Distances are metres; the B3 street
//! is y = 0.

use super::panels::{Paint, Panels, light, paint, vary};
use crate::model::sky::sun_direction;
use bevy_math::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Style {
    /// Curtain wall with projecting fins and a glowing crown.
    Glass,
    /// Apartments with a balcony to every other bay.
    Homes,
    /// Punched windows between piers, stepping in twice.
    Stone,
    /// Planted terraces.
    Garden,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Tower {
    pub x: f32,
    pub z: f32,
    pub width: f32,
    pub height: f32,
    pub style: Style,
}

const fn tower(x: f32, z: f32, width: f32, height: f32, style: Style) -> Tower {
    Tower {
        x,
        z,
        width,
        height,
        style,
    }
}

/// Low roofs across the middle keep the train, the bay and the sun in view.
pub(crate) const TOWERS: [Tower; 22] = [
    // The terrace's own block.
    tower(-29., 39., 13., 14., Style::Garden),
    tower(-8., 48., 12., 6., Style::Glass),
    tower(24., 44., 14., 17., Style::Homes),
    // Behind the viaduct.
    tower(-64., 74., 17., 28., Style::Stone),
    tower(-40., 84., 19., 43., Style::Glass),
    tower(-19., 70., 14., 18., Style::Homes),
    tower(16., 92., 18., 25., Style::Garden),
    tower(39., 78., 15., 35., Style::Stone),
    tower(63., 74., 17., 22., Style::Homes),
    tower(-92., 74., 22., 30., Style::Homes),
    tower(-118., 88., 24., 46., Style::Glass),
    tower(-70., 96., 16., 24., Style::Garden),
    tower(96., 84., 20., 40., Style::Glass),
    tower(120., 74., 24., 27., Style::Garden),
    tower(74., 96., 18., 56., Style::Glass),
    tower(44., 97., 15., 30., Style::Homes),
    // Down the street on either side.
    tower(-64., 33., 18., 26., Style::Stone),
    tower(64., 33., 18., 31., Style::Glass),
    tower(-88., 36., 22., 40., Style::Homes),
    tower(90., 36., 22., 36., Style::Stone),
    tower(-121., 34., 24., 33., Style::Glass),
    tower(121., 34., 24., 44., Style::Homes),
];

/// The train runs into a station hall at each end of the district.
const HALL_X: f32 = 144.;
const HALL: Vec3 = Vec3::new(20., 25., 20.);

/// North and south limits of the viaduct, with its catenary clearance.
#[cfg(test)]
const VIADUCT: (f32, f32) = (54.3, 57.7);
const PLOT: f32 = 5.;
const PLOTS_X: usize = 60;
const PLOTS_Z: usize = 17;
/// The back of the covered pavement, where the paving takes over.
pub(crate) const PLAZA: f32 = 21.31;
pub(crate) const QUAY: f32 = PLAZA + PLOT * PLOTS_Z as f32;

/// One storey range: bottom, top and the share of the tower's width it keeps.
pub(crate) fn tiers(tower: &Tower) -> Vec<(f32, f32, f32)> {
    let h = tower.height;
    if h < 10. {
        return vec![(0., h, 1.)];
    }
    let cuts: &[(f32, f32)] = match tower.style {
        Style::Glass => &[(0.84, 1.), (1., 0.8)],
        Style::Homes => &[(0.14, 1.), (0.9, 0.86), (1., 0.55)],
        Style::Stone => &[(0.48, 1.), (0.82, 0.8), (1., 0.56)],
        Style::Garden => &[(0.38, 1.), (0.62, 0.86), (0.84, 0.7), (1., 0.5)],
    };
    let mut from = 0.;
    cuts.iter()
        .map(|&(share, width)| {
            let tier = (from, share * h, width);
            from = share * h;
            tier
        })
        .collect()
}

/// Offices light in suites of two bays and homes one room at a time.
pub(crate) fn window(tower: usize, face: usize, floor: usize, bay: usize) -> Option<Vec3> {
    let homes = TOWERS[tower].style == Style::Homes;
    let suite = if homes { bay } else { bay / 2 };
    let seed = tower * 4 + face;
    let occupied = vary(suite, floor, seed);
    let gain = 0.62 + 0.38 * vary(bay, floor, seed + 211);
    if occupied > 0.93 {
        Some(Vec3::new(0.36, 0.56, 0.86) * gain)
    } else if occupied > 0.62 {
        Some(Vec3::new(0.98, 0.55, 0.23) * gain)
    } else {
        None
    }
}

/// Air between here and there lifts the darks towards the horizon.
fn haze(color: Vec3, distance: f32) -> Vec3 {
    let amount = ((distance - 45.) / 260.).clamp(0., 0.42);
    color
        .lerp(Vec3::new(0.66, 0.37, 0.28), amount)
        .min(Vec3::ONE)
}

/// One upright face, addressed by metres along it and up it.
struct Wall {
    centre: Vec3,
    normal: Vec3,
    along: Vec3,
}

impl Wall {
    fn at(&self, u: f32, y: f32, proud: f32) -> Vec3 {
        self.centre + self.along * u + Vec3::Y * y + self.normal * proud
    }

    /// `low` colours the lower edge and `high` the upper one.
    fn pane(&self, to: &mut Panels, u: [f32; 2], y: [f32; 2], proud: f32, low: Vec3, high: Vec3) {
        let (low, high) = (paint(low), paint(high));
        to.quad(
            [
                self.at(u[0], y[0], proud),
                self.at(u[1], y[0], proud),
                self.at(u[1], y[1], proud),
                self.at(u[0], y[1], proud),
            ],
            [low, low, high, high],
        );
    }
}

fn palette(style: Style, index: usize) -> (Vec3, Vec3) {
    // Wall, then fins, balconies and cornices.
    let (wall, trim) = match style {
        Style::Glass => (Vec3::new(0.15, 0.18, 0.23), Vec3::new(0.33, 0.35, 0.38)),
        Style::Homes => (Vec3::new(0.56, 0.45, 0.36), Vec3::new(0.70, 0.64, 0.56)),
        Style::Stone => (Vec3::new(0.40, 0.28, 0.23), Vec3::new(0.54, 0.42, 0.34)),
        Style::Garden => (Vec3::new(0.42, 0.40, 0.38), Vec3::new(0.58, 0.54, 0.49)),
    };
    let tone = 0.86 + 0.28 * vary(index, 0, 77);
    (wall * tone, trim * tone)
}

fn facade(
    index: usize,
    tier: (f32, f32, f32),
    face: usize,
    wall: &Wall,
    half: f32,
    city: &mut Panels,
    lamps: &mut Panels,
) {
    let tower = &TOWERS[index];
    let distance = Vec3::new(tower.x, 0., tower.z).length();
    let (body, trim) = palette(tower.style, index);
    let lit = light(wall.normal);
    let (bottom, top, _) = tier;
    let floors = (((top - bottom) / 3.3).round() as usize).max(1);
    let storey = (top - bottom) / floors as f32;
    let (pitch, fill, sill, head) = match tower.style {
        Style::Glass => (1.75, 0.94, 0.16, 0.93),
        Style::Homes => (2.3, 0.66, 0.1, 0.8),
        Style::Stone => (2.0, 0.5, 0.22, 0.82),
        Style::Garden => (2.2, 0.84, 0.2, 0.86),
    };
    let bays = ((2. * half / pitch).round() as usize).max(2);
    let bay_width = 2. * half / bays as f32;
    // Corners and the street are where the sky is hidden.
    let open = |y: f32| 0.5 + 0.5 * (y / 9.).min(1.);
    for floor in 0..floors {
        let y = bottom + floor as f32 * storey;
        let number = (y / 3.3).round() as usize;
        let under_step = if floor + 1 == floors { 0.86 } else { 1. };
        wall.pane(
            city,
            [-half, half],
            [y, y + storey],
            0.,
            haze(body * lit * open(y), distance),
            haze(body * lit * open(y + storey) * under_step, distance),
        );
        for bay in 0..bays {
            let u = (bay as f32 + 0.5) * bay_width - half;
            let u = [u - bay_width * fill * 0.5, u + bay_width * fill * 0.5];
            let (low, high) = (y + storey * sill, y + storey * head);
            // Each pane sits at its own slight angle to the sky. Panes on
            // the sunward side pick up the whole sunset.
            let tilt = 0.7 + 0.6 * vary(bay, number, index * 4 + face + 400);
            let sunset = Vec3::new(0.62, 0.33, 0.17) * (-wall.normal.x).max(0.);
            let sky = (Vec3::new(0.25, 0.27, 0.34) + sunset) * tilt * open(high);
            wall.pane(
                city,
                u,
                [low, high],
                0.03,
                haze(sky * 0.34, distance),
                haze(sky, distance),
            );
            // The reveal throws a shadow over the head of the glass.
            wall.pane(
                city,
                u,
                [high - 0.2, high],
                0.05,
                haze(sky * 0.5, distance),
                haze(sky * 0.22, distance),
            );
            if let Some(color) = window(index, face, number, bay) {
                let color = color * (1. - distance / 320.);
                // Ceiling light is strongest at the top; blinds hang unevenly.
                let drop = vary(bay, number, index + 900) * 0.45 * (high - low);
                wall.pane(lamps, u, [low, high - drop], 0.07, color * 0.55, color);
            }
            let balcony =
                tower.style == Style::Homes && bottom > 0. && (bay + number / 5).is_multiple_of(2);
            if balcony {
                let at = wall.at((u[0] + u[1]) * 0.5, y + 0.09, 0.55);
                let long = wall.along.abs() * bay_width * 0.96;
                let deep = wall.normal.abs();
                let shade = haze(trim, distance);
                city.solid(at, long + deep * 1.1 + Vec3::Y * 0.18, shade);
                city.solid(
                    at + wall.normal * 0.52 + Vec3::Y * 0.55,
                    long + deep * 0.05 + Vec3::Y * 0.92,
                    haze(Vec3::new(0.24, 0.31, 0.35), distance),
                );
            }
        }
    }
    // Vertical fins and piers catch the raking light between the panes.
    let every = match tower.style {
        Style::Glass => 2,
        Style::Stone => 1,
        Style::Homes | Style::Garden => 0,
    };
    if every > 0 {
        for line in (0..=bays).step_by(every) {
            let u = line as f32 * bay_width - half;
            let out = if tower.style == Style::Glass {
                0.36
            } else {
                0.24
            };
            city.solid(
                wall.at(u, (bottom + top) * 0.5, out * 0.5),
                wall.along.abs() * 0.22 + wall.normal.abs() * out + Vec3::Y * (top - bottom),
                haze(trim, distance),
            );
        }
    }
}

fn raise(index: usize, city: &mut Panels, lamps: &mut Panels) {
    let tower = &TOWERS[index];
    let ground = Vec3::new(tower.x, 0., tower.z);
    let distance = ground.length();
    let (body, trim) = palette(tower.style, index);
    let steps = tiers(tower);
    for (step, &tier) in steps.iter().enumerate() {
        let (_, top, share) = tier;
        let half = tower.width * share * 0.5;
        for (face, normal) in [-Vec3::Z, -Vec3::X, Vec3::X].into_iter().enumerate() {
            // The camera never leaves the office, 16 m either side of zero.
            if (normal.x != 0.) && (tower.x + normal.x * half) * normal.x > 16. {
                continue;
            }
            let wall = Wall {
                centre: ground + normal * half,
                normal,
                along: Vec3::Y.cross(normal),
            };
            facade(index, tier, face, &wall, half, city, lamps);
        }
        // A projecting coping with a roof inside it closes the tier.
        let wide = 2. * half + 0.5;
        city.solid(
            ground + Vec3::Y * (top + 0.2),
            Vec3::new(wide, 0.4, wide),
            haze(trim, distance),
        );
        city.solid(
            ground + Vec3::Y * (top + 0.42),
            Vec3::new(wide - 0.7, 0.05, wide - 0.7),
            haze(body * 0.6, distance),
        );
        if tower.style == Style::Garden {
            for i in 0..9 {
                let u = (i as f32 - 4.) * half * 0.22;
                let h = 0.5 + 0.8 * vary(i, step, index);
                city.solid(
                    ground + Vec3::new(u, top + 0.4 + h * 0.5, 0.45 - half),
                    Vec3::new(half * 0.19, h, 0.8),
                    haze(Vec3::new(0.09, 0.17, 0.07), distance),
                );
            }
        }
    }
    let crown = steps.last().map_or(tower.width, |t| t.2 * tower.width) * 0.5;
    let roof = tower.height + 0.4;
    // Plant room, tanks and ducts break the roofline seen from upstairs.
    city.solid(
        ground + Vec3::new(crown * 0.2, roof + 0.9, 0.),
        Vec3::new(crown * 0.9, 1.8, crown * 0.8),
        haze(body * 0.8, distance),
    );
    for i in 0..3 {
        city.solid(
            ground + Vec3::new(-crown * 0.6, roof + 0.35, crown * (i as f32 - 1.) * 0.5),
            Vec3::new(crown * 0.34, 0.7, crown * 0.3),
            haze(Vec3::splat(0.36), distance),
        );
    }
    if tower.style == Style::Glass {
        // A lit cornice, brightest along the edge facing us.
        lamps.block(
            ground + Vec3::new(0., roof + 0.03, -crown - 0.28),
            Vec3::new(crown * 2., 0.13, 0.06),
            paint(Vec3::new(0.5, 0.86, 1.) * (1. - distance / 300.)),
        );
    }
    if tower.height >= 40. {
        let mast = tower.height * 0.17;
        city.solid(
            ground + Vec3::Y * (roof + 1.8 + mast * 0.5),
            Vec3::new(0.3, mast, 0.3),
            haze(Vec3::splat(0.2), distance),
        );
        lamps.block(
            ground + Vec3::Y * (roof + 1.8 + mast),
            Vec3::splat(0.55),
            [1.6, 0.05, 0.03, 1.],
        );
    }
    // Lobby light on the paving in front of the entrance.
    lamps.pool(
        ground + Vec3::new(0., 0.01, -tower.width * 0.5 - 1.2),
        tower.width * 0.42,
        2.4,
        Vec3::new(0.34, 0.19, 0.075),
    );
}

/// The avenue under the viaduct and the two that meet it from the street.
pub(crate) fn avenue(x: f32, z: f32) -> bool {
    let cross = PLAZA + PLOT * 6.;
    (cross..cross + 2. * PLOT).contains(&z)
        || ((45. ..55.).contains(&x.abs()) && (PLAZA..cross).contains(&z))
}

/// Lamp standards along those avenues and the quay: x, z.
pub(crate) fn lamps() -> Vec<(f32, f32)> {
    let mut posts = Vec::new();
    for side in [-1., 1.] {
        for i in 0..3 {
            posts.push((side * 44.2, 26. + i as f32 * 10.));
        }
        for i in 0..5 {
            posts.push((side * (8. + i as f32 * 20.), 61.9));
        }
    }
    for i in -7..=7 {
        posts.push((i as f32 * 18. + 4., QUAY - 0.9));
    }
    posts
}

/// Stalls beside the terrace: x, z and which way the bonnet points.
pub(crate) fn parked() -> Vec<(f32, f32, usize)> {
    let mut cars = Vec::new();
    for (side, turns) in [(-1., 0), (1., 2)] {
        for stall in 0..7 {
            if vary(stall, turns, 31) > 0.24 {
                cars.push((side * 39.2, 24.4 + stall as f32 * 3., turns));
            }
        }
    }
    cars
}

fn standard(city: &mut Panels, glow: &mut Panels, x: f32, z: f32, y: f32) {
    let metal = Vec3::new(0.10, 0.11, 0.13);
    city.solid(Vec3::new(x, y + 2.3, z), Vec3::new(0.12, 4.6, 0.12), metal);
    city.solid(Vec3::new(x, y + 0.2, z), Vec3::new(0.3, 0.4, 0.3), metal);
    city.solid(
        Vec3::new(x, y + 4.6, z - 0.5),
        Vec3::new(0.12, 0.1, 1.2),
        metal,
    );
    glow.block(
        Vec3::new(x, y + 4.52, z - 0.85),
        Vec3::new(0.2, 0.06, 0.5),
        [1.5, 0.95, 0.46, 1.],
    );
    glow.pool(
        Vec3::new(x, y + 0.012, z - 0.85),
        4.4,
        3.4,
        Vec3::new(0.40, 0.23, 0.095),
    );
}

fn ground(city: &mut Panels, glow: &mut Panels) {
    const Y: f32 = -0.03;
    for i in 0..PLOTS_X {
        for j in 0..PLOTS_Z {
            let x = (i as f32 - PLOTS_X as f32 * 0.5) * PLOT;
            let z = PLAZA + j as f32 * PLOT;
            let middle = Vec3::new(x + PLOT * 0.5, 0., z + PLOT * 0.5);
            let tone = 0.95 + 0.10 * vary(i, j, 9);
            let albedo = if avenue(middle.x, middle.z) {
                Vec3::new(0.060, 0.066, 0.085)
            } else {
                Vec3::new(0.235, 0.21, 0.185)
            } * tone;
            // The paving darkens in the lee of each building.
            let shade = |x: f32, z: f32| -> Paint {
                let gap = TOWERS
                    .iter()
                    .map(|t| ((x - t.x).abs()).max((z - t.z).abs()) - t.width * 0.5)
                    .fold(f32::MAX, f32::min);
                let open = 0.48 + 0.52 * (gap / 7.).clamp(0., 1.);
                paint(haze(albedo * light(Vec3::Y) * open, x.hypot(z)))
            };
            let corners = [(x, z + PLOT), (x + PLOT, z + PLOT), (x + PLOT, z), (x, z)];
            city.quad(
                corners.map(|(x, z)| Vec3::new(x, Y, z)),
                corners.map(|(x, z)| shade(x, z)),
            );
        }
    }
    let line = Vec3::new(0.52, 0.48, 0.42);
    for i in -24..=24 {
        city.solid(
            Vec3::new(i as f32 * 6., Y + 0.01, PLAZA + 7. * PLOT),
            Vec3::new(2.4, 0.01, 0.14),
            line,
        );
    }
    for side in [-1., 1.] {
        for i in 0..5 {
            city.solid(
                Vec3::new(side * 50., Y + 0.01, 24. + i as f32 * 6.),
                Vec3::new(0.14, 0.01, 2.4),
                line,
            );
        }
        for stall in 0..=7 {
            city.solid(
                Vec3::new(side * 39.2, Y + 0.01, 22.9 + stall as f32 * 3.),
                Vec3::new(5., 0.01, 0.1),
                line,
            );
        }
        city.solid(
            Vec3::new(side * HALL_X, HALL.y * 0.5, 56.),
            HALL,
            haze(Vec3::new(0.30, 0.27, 0.27), HALL_X),
        );
    }
    for (x, z) in lamps() {
        standard(city, glow, x, z, Y);
    }
    // The quay wall and its rail.
    city.solid(
        Vec3::new(0., -0.8, QUAY + 0.2),
        Vec3::new(300., 1.8, 0.4),
        haze(Vec3::new(0.34, 0.30, 0.27), QUAY),
    );
    water(city);
}

/// Sunlight lies on the bay in broken bars, widening towards the viewer.
fn water(city: &mut Panels) {
    const ROWS: usize = 26;
    const COLUMNS: usize = 78;
    let [sun_x, _, sun_z] = sun_direction();
    let bearing = sun_x / sun_z;
    let step = (158. - QUAY) / ROWS as f32;
    for row in 0..ROWS {
        let z = QUAY + row as f32 * step;
        let far = row as f32 / ROWS as f32;
        let base = Vec3::new(0.11, 0.14, 0.21).lerp(Vec3::new(0.60, 0.35, 0.26), far.powf(1.3));
        for column in 0..COLUMNS {
            let x = (column as f32 - COLUMNS as f32 * 0.5) * 4.;
            let tint = |x: f32, z: f32| {
                let off = (x / z - bearing) / 0.13;
                let glint = (-off * off).exp() * vary(column / 2, row, 51).powi(2);
                let swell = 0.88 + 0.24 * vary(column / 3, row, 52);
                paint((base * swell + Vec3::new(0.72, 0.40, 0.14) * glint).min(Vec3::ONE))
            };
            let corners = [(x, z + step), (x + 4., z + step), (x + 4., z), (x, z)];
            city.quad(
                corners.map(|(x, z)| Vec3::new(x, -1.2, z)),
                corners.map(|(x, z)| tint(x, z)),
            );
        }
    }
    // Two headlands across the bay, the farther one nearly lost in the haze.
    for (layer, radius, color) in [
        (0, 151., Vec3::new(0.56, 0.33, 0.28)),
        (1, 146., Vec3::new(0.35, 0.23, 0.24)),
    ] {
        for i in 0..150 {
            let angle = (i as f32 / 149. - 0.5) * 3.6;
            let at = Vec3::new(angle.sin(), 0., angle.cos()) * radius;
            if at.z < QUAY + 3. {
                continue;
            }
            let low = ((angle.tan() - bearing).abs() * 2.6).min(1.);
            let height =
                (2. + 15. * vary(i / 2, layer, 61) * low) * if layer == 0 { 1.35 } else { 1. };
            let half = Vec3::new(angle.cos(), 0., -angle.sin()) * 2.1;
            let foot = Vec3::Y * -1.2;
            let peak = Vec3::Y * height;
            let (low, high) = (paint(color * 1.15), paint(color * 0.86));
            city.quad(
                [
                    at + half + foot,
                    at - half + foot,
                    at - half + peak,
                    at + half + peak,
                ],
                [low, low, high, high],
            );
        }
    }
}

/// The city by day and, separately, everything in it that shines at night.
pub(crate) fn build() -> (Panels, Panels) {
    let mut city = Panels::default();
    let mut glow = Panels::default();
    ground(&mut city, &mut glow);
    for index in 0..TOWERS.len() {
        raise(index, &mut city, &mut glow);
    }
    (city, glow)
}

#[cfg(test)]
mod tests {
    use super::super::panels::tests::triangles;
    use super::*;

    #[test]
    fn towers_stand_clear_of_each_other_the_railway_and_the_road() {
        for (i, a) in TOWERS.iter().enumerate() {
            let half = a.width * 0.5;
            assert!(a.z - half > PLAZA, "{a:?} blocks the pavement");
            assert!(a.z + half < QUAY, "{a:?} stands in the bay");
            assert!(
                a.z + half < VIADUCT.0 || a.z - half > VIADUCT.1,
                "{a:?} blocks the railway"
            );
            assert!(a.x.abs() + half < HALL_X - HALL.x * 0.5);
            for b in &TOWERS[i + 1..] {
                let apart = (a.x - b.x).abs().max((a.z - b.z).abs());
                assert!(apart > half + b.width * 0.5, "{a:?} overlaps {b:?}");
            }
        }
    }

    #[test]
    fn every_tower_steps_in_as_it_rises() {
        for tower in &TOWERS {
            let tiers = tiers(tower);
            assert_eq!(tiers[0].0, 0.);
            assert!((tiers[tiers.len() - 1].1 - tower.height).abs() < 0.001);
            for pair in tiers.windows(2) {
                assert_eq!(pair[0].1, pair[1].0);
                assert!(pair[1].2 < pair[0].2);
            }
        }
    }

    #[test]
    fn a_plausible_share_of_windows_is_occupied() {
        let mut lit = 0;
        let mut colours = std::collections::BTreeSet::new();
        for tower in 0..TOWERS.len() {
            for floor in 0..10 {
                for bay in 0..8 {
                    if let Some(color) = window(tower, 0, floor, bay) {
                        lit += 1;
                        colours.insert((color.x * 1000.) as u32);
                    }
                }
            }
        }
        let share = lit as f32 / (TOWERS.len() * 80) as f32;
        assert!(
            (0.28..0.48).contains(&share),
            "{share} of the panes are lit"
        );
        assert!(colours.len() > 100);
    }

    #[test]
    fn street_lamps_and_parked_cars_keep_to_their_places() {
        let clear = |x: f32, z: f32, room: f32| {
            TOWERS
                .iter()
                .all(|t| (x - t.x).abs().max((z - t.z).abs()) > t.width * 0.5 + room)
        };
        for (x, z) in lamps() {
            assert!(!avenue(x, z), "lamp in the carriageway at {x}, {z}");
            assert!(clear(x, z, 0.2), "lamp inside a building at {x}, {z}");
        }
        let cars = parked();
        assert!(cars.len() >= 8);
        for (x, z, _) in cars {
            assert!(x.abs() - 2.3 > 32.3, "parked under the terrace");
            assert!(!avenue(x - 2.3, z) && !avenue(x + 2.3, z));
            assert!(clear(x, z, 1.));
        }
    }

    #[test]
    fn the_city_is_bounded_in_size_and_brightness() {
        let (city, glow) = build();
        assert!(city.points.len() < 260_000, "{}", city.points.len());
        assert!(glow.points.len() < 40_000, "{}", glow.points.len());
        assert_eq!(city.points.len(), city.colors.len());
        assert!(city.colors.iter().flatten().all(|c| (0. ..=1.).contains(c)));
        assert!(glow.colors.iter().flatten().all(|c| (0. ..=2.).contains(c)));
    }

    #[test]
    fn facades_ground_and_headlands_face_the_office() {
        let (city, _) = build();
        let eye = Vec3::new(0., 60., 0.);
        for (at, normal) in triangles(&city) {
            // Level ground looks up; no wall may be wound away on both axes.
            let flat = normal.x.abs() + normal.z.abs() < 1e-4;
            if flat && at.y < 0. && normal.length() > 5. {
                assert!(normal.y > 0. || at.y < -1.3, "{at} faces down");
            }
            if at.x.hypot(at.z) > 145.5 && at.z > QUAY + 3. && !flat {
                assert!(normal.dot(eye.with_y(at.y) - at) > 0., "{at} faces away");
            }
        }
        // A pane on the first tower's street face.
        let front = TOWERS[0].z - TOWERS[0].width * 0.5;
        assert!(
            triangles(&city)
                .iter()
                .any(|(at, n)| (at.z - front + 0.03).abs() < 1e-3 && n.z < 0.)
        );
    }

    #[test]
    fn the_merged_district_mesh_stays_within_its_vertex_budget() {
        // Counts measured from the builders. `city::build` is 123_168
        // vertices (41_056 triangles) for daylight and 21_366 (7_122) for
        // glow. Merged with the 11 parked cars `environment::spawn_viaduct`
        // appends via `vehicle::build` (3_792 vertices each, lights off),
        // the daylight mesh is 164_880 vertices and 54_960 triangles. That
        // function also appends the viaduct and terrace, which live in
        // world/environment.rs and are outside this guard. Only vertex work
        // is bounded; frame time on a phone needs a real device run.
        let (mut city, glow) = build();
        assert!(city.points.len() <= 123_168, "{}", city.points.len());
        assert!(city.points.len() / 3 <= 41_056);
        assert!(glow.points.len() <= 21_366, "{}", glow.points.len());
        assert!(glow.points.len() / 3 <= 7_122);
        let parked = parked();
        assert_eq!(parked.len(), 11);
        for (i, (x, z, turns)) in parked.into_iter().enumerate() {
            let car = super::super::vehicle::build([0.4, 0.4, 0.4], i % 3 == 0, false);
            city.append(&car, Vec3::new(x, -0.03, z), turns);
        }
        assert!(city.points.len() <= 164_880, "{}", city.points.len());
        assert!(city.points.len() / 3 <= 54_960);
    }
}
