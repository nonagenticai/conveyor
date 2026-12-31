//! The covered shopping street under the terrace, and the road in front.
//! Each unit is a real room three metres deep behind an open shopfront.

use super::panels::{Paint, Panels, light, paint, vary};
use super::{LAMP_XS, LAMP_Z, PAVEMENT, PAVEMENT_TOP, ROAD, SHOP_FRONT};
use bevy_math::Vec3;

/// Where the back walls stand; the podium fills the space behind them.
pub(crate) const SHOP_BACK: f32 = 24.2;
const BAY: f32 = 6.;
const HEAD: f32 = 1.84;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trade {
    Cafe,
    Clothes,
    Gallery,
    Florist,
    Closed,
}

pub(crate) const UNITS: [(Trade, &str); 10] = [
    (Trade::Cafe, "HARBOUR CAFE"),
    (Trade::Clothes, "ATELIER 9"),
    (Trade::Closed, "KEYS"),
    (Trade::Gallery, "GALLERY"),
    (Trade::Florist, "FLORA"),
    (Trade::Cafe, "BAKERY"),
    (Trade::Clothes, "NORTH AND CO"),
    (Trade::Closed, "RECORDS"),
    (Trade::Gallery, "PRINT ROOM"),
    (Trade::Florist, "GREENHOUSE"),
];

pub(crate) fn centre(unit: usize) -> f32 {
    (unit as f32 - UNITS.len() as f32 * 0.5 + 0.5) * BAY
}

#[derive(Default)]
pub(crate) struct Arcade {
    /// Masonry, frames and paving: follows the daylight.
    pub shell: Panels,
    /// Rooms and signs lit by their own lamps, day and night.
    pub rooms: Panels,
    /// Light thrown out onto the pavement and the kerb. Additive.
    pub glow: Panels,
    /// Reflections in the wet road. Additive.
    pub glints: Panels,
}

/// The room's lamps are overhead and near the glass.
fn indoors(normal: Vec3, at: Vec3) -> f32 {
    let depth = 1. - 0.15 * (at.z - SHOP_FRONT).clamp(0., 3.);
    let foot = if normal.y == 0. { 0.8 + 0.1 * at.y } else { 1. };
    depth * foot * (0.66 + 0.24 * normal.y + 0.12 * (-normal.z).max(0.))
}

struct Room<'a> {
    x: f32,
    out: &'a mut Panels,
}

impl Room<'_> {
    /// Placed by its foot, measured from the pavement and back from the glass.
    fn put(&mut self, x: f32, y: f32, z: f32, size: [f32; 3], color: [f32; 3]) {
        let size = Vec3::from_array(size);
        let color = Vec3::from_array(color);
        let centre = Vec3::new(self.x + x, PAVEMENT_TOP + y + size.y * 0.5, SHOP_FRONT + z);
        self.out
            .shaded(centre, size, |normal, at| color * indoors(normal, at));
    }

    fn lamp(&mut self, x: f32, y: f32, z: f32, size: [f32; 3], color: Paint) {
        let centre = Vec3::new(self.x + x, PAVEMENT_TOP + y, SHOP_FRONT + z);
        self.out.block(centre, Vec3::from_array(size), color);
    }

    fn walls(&mut self, wall: [f32; 3], floor: [f32; 3]) {
        self.put(0., 0.006, 1.5, [5.9, 0.012, 2.96], floor);
        self.put(0., 0., 2.94, [5.9, 2.1, 0.06], wall);
        for side in [-1., 1.] {
            self.put(side * 2.92, 0., 1.55, [0.06, 2.1, 2.8], wall);
        }
        self.put(0., 2.06, 1.5, [5.9, 0.05, 2.96], wall.map(|c| c * 1.15));
    }

    fn cafe(&mut self, seed: usize) {
        self.walls([0.36, 0.25, 0.17], [0.26, 0.19, 0.14]);
        self.put(-0.5, 0., 1.95, [3.5, 1.02, 0.6], [0.30, 0.15, 0.075]);
        self.put(-0.5, 1.02, 1.93, [3.64, 0.05, 0.7], [0.62, 0.57, 0.50]);
        // Machine, grinder and a glass case of pastries.
        self.put(-1.5, 1.07, 1.98, [0.62, 0.38, 0.4], [0.50, 0.52, 0.54]);
        self.put(-1.5, 1.14, 1.76, [0.5, 0.1, 0.06], [0.08, 0.08, 0.09]);
        self.put(-0.98, 1.07, 1.98, [0.16, 0.44, 0.2], [0.09, 0.09, 0.10]);
        for i in 0..5 {
            let x = 0.1 + i as f32 * 0.19;
            self.put(x, 1.09, 1.85, [0.13, 0.07, 0.16], [0.66, 0.40, 0.16]);
        }
        self.put(0.48, 1.32, 1.93, [1.02, 0.02, 0.4], [0.55, 0.55, 0.52]);
        // Chalkboard, with a line for every drink.
        self.put(-0.5, 1.28, 2.88, [2.5, 0.62, 0.04], [0.055, 0.06, 0.06]);
        for i in 0..8 {
            let long = 0.45 + 0.4 * vary(i, 0, seed);
            let x = if i < 4 { -1.05 } else { 0.1 };
            let y = 1.72 - 0.115 * (i % 4) as f32;
            self.put(x, y, 2.85, [long, 0.024, 0.01], [0.62, 0.59, 0.52]);
        }
        for i in 0..3 {
            let x = -1.6 + i as f32 * 1.1;
            self.put(x, 1.56, 1.5, [0.012, 0.5, 0.012], [0.05, 0.05, 0.05]);
            self.put(x, 1.44, 1.5, [0.26, 0.13, 0.26], [0.10, 0.12, 0.11]);
            self.lamp(x, 1.42, 1.5, [0.18, 0.03, 0.18], [1.7, 1.15, 0.58, 1.]);
            self.put(x, 0.66, 1.32, [0.32, 0.05, 0.32], [0.38, 0.22, 0.11]);
            self.put(x, 0., 1.32, [0.05, 0.66, 0.05], [0.10, 0.10, 0.11]);
        }
        // A table in the window.
        self.put(2.0, 0.70, 0.75, [0.66, 0.04, 0.66], [0.58, 0.52, 0.44]);
        self.put(2.0, 0., 0.75, [0.07, 0.7, 0.07], [0.09, 0.09, 0.10]);
        self.put(2.0, 0.74, 0.7, [0.08, 0.09, 0.08], [0.72, 0.70, 0.65]);
    }

    fn clothes(&mut self, seed: usize) {
        self.walls([0.52, 0.48, 0.43], [0.32, 0.25, 0.18]);
        let cloth = [
            [0.13, 0.17, 0.24],
            [0.52, 0.45, 0.35],
            [0.27, 0.12, 0.10],
            [0.17, 0.23, 0.18],
            [0.60, 0.57, 0.52],
            [0.09, 0.09, 0.11],
        ];
        for (rail, z) in [(-1.35, 2.35), (1.35, 2.35)] {
            self.put(rail, 1.5, z, [2.0, 0.025, 0.025], [0.42, 0.36, 0.24]);
            for i in 0..13 {
                let at = rail - 0.9 + i as f32 * 0.15;
                let long = 0.72 + 0.3 * vary(i, 1, seed);
                let pick = (vary(i / 2, rail as usize + 2, seed) * 5.99) as usize;
                self.put(at, 1.47 - long, z, [0.085, long, 0.42], cloth[pick]);
            }
        }
        for (i, x) in [-1.7, -0.75].into_iter().enumerate() {
            let coat = cloth[(seed + i * 2) % 5];
            let form = [0.56, 0.51, 0.45];
            self.put(x, 0., 0.7, [0.5, 0.05, 0.4], [0.09, 0.09, 0.10]);
            for leg in [-0.08, 0.08] {
                self.put(x + leg, 0.05, 0.7, [0.12, 0.72, 0.14], cloth[5]);
            }
            self.put(x, 0.74, 0.7, [0.37, 0.62, 0.21], coat);
            for arm in [-0.235, 0.235] {
                self.put(x + arm, 0.78, 0.7, [0.09, 0.54, 0.13], coat);
            }
            self.put(x, 1.36, 0.7, [0.09, 0.07, 0.09], form);
            self.put(x, 1.42, 0.7, [0.16, 0.22, 0.18], form);
        }
        self.put(1.5, 0., 1.0, [1.3, 0.72, 0.6], [0.42, 0.29, 0.17]);
        for i in 0..4 {
            let x = 1.05 + i as f32 * 0.3;
            self.put(x, 0.72, 1.0, [0.25, 0.1, 0.34], cloth[(seed + i) % 5]);
        }
        self.tracks();
    }

    fn tracks(&mut self) {
        for i in 0..4 {
            let x = -2.1 + i as f32 * 1.4;
            self.put(x, 1.95, 1.1, [0.09, 0.11, 0.14], [0.08, 0.08, 0.09]);
            self.lamp(x, 1.94, 1.1, [0.07, 0.02, 0.11], [1.6, 1.38, 1.05, 1.]);
        }
    }

    fn gallery(&mut self, seed: usize) {
        self.walls([0.60, 0.58, 0.55], [0.30, 0.29, 0.28]);
        let inks = [
            [0.50, 0.17, 0.09],
            [0.07, 0.18, 0.27],
            [0.56, 0.38, 0.14],
            [0.13, 0.25, 0.20],
        ];
        for (i, (x, wide)) in [(-1.75, 1.35), (0.05, 1.5), (1.85, 1.2)]
            .into_iter()
            .enumerate()
        {
            let pick = |k: usize| inks[(seed + i + k) % 4];
            self.put(x, 0.62, 2.89, [wide, 1.12, 0.04], [0.07, 0.06, 0.055]);
            self.put(x, 0.66, 2.86, [wide - 0.08, 1.04, 0.03], [0.62, 0.58, 0.50]);
            let split = 0.3 + 0.4 * vary(i, 3, seed);
            self.put(x, 0.72, 2.84, [wide - 0.22, 0.9 * split, 0.02], pick(0));
            self.put(
                x + wide * (split - 0.5) * 0.5,
                0.72 + 0.9 * split,
                2.84,
                [wide * 0.36, 0.86 * (1. - split), 0.02],
                pick(1),
            );
        }
        self.put(-0.9, 0., 1.35, [0.42, 0.86, 0.42], [0.60, 0.58, 0.55]);
        for i in 0..5 {
            let y = 0.86 + i as f32 * 0.09;
            let size = 0.3 - 0.045 * i as f32;
            let lean = 0.05 * (i as f32 * 1.7).sin();
            self.put(
                -0.9 + lean,
                y,
                1.35,
                [size, 0.095, size],
                [0.30, 0.21, 0.11],
            );
        }
        self.put(1.1, 0.36, 1.5, [1.5, 0.08, 0.42], [0.36, 0.23, 0.13]);
        for end in [0.5, 1.7] {
            self.put(end, 0., 1.5, [0.07, 0.36, 0.38], [0.09, 0.09, 0.10]);
        }
        self.tracks();
    }

    fn florist(&mut self, seed: usize) {
        self.walls([0.25, 0.30, 0.25], [0.24, 0.22, 0.20]);
        let petals = [
            [0.62, 0.17, 0.20],
            [0.66, 0.46, 0.12],
            [0.60, 0.50, 0.56],
            [0.40, 0.17, 0.36],
        ];
        for tier in 0..3 {
            let (y, z) = (0.26 + tier as f32 * 0.32, 1.0 + tier as f32 * 0.52);
            self.put(0.2, y - 0.05, z, [4.4, 0.05, 0.44], [0.36, 0.22, 0.12]);
            for i in 0..11 {
                let x = -1.85 + i as f32 * 0.41;
                let tall = 0.14 + 0.2 * vary(i, tier, seed);
                self.put(x, y, z, [0.2, 0.16, 0.2], [0.42, 0.22, 0.13]);
                self.put(x, y + 0.15, z, [0.27, tall, 0.27], [0.10, 0.22, 0.08]);
                if vary(i, tier, seed + 5) > 0.4 {
                    let bloom = petals[(i / 2 + tier + seed) % 4];
                    self.put(x, y + 0.13 + tall, z, [0.21, 0.09, 0.21], bloom);
                }
            }
        }
        for i in 0..5 {
            let x = -2.2 + i as f32 * 1.1;
            let drop = 0.25 + 0.35 * vary(i, 9, seed);
            self.put(x, 2.02 - drop, 0.8, [0.3, drop, 0.3], [0.09, 0.21, 0.085]);
        }
        self.lamp(0., 2.03, 1.5, [4.2, 0.03, 0.08], [1.5, 1.3, 0.95, 1.]);
    }
}

/// Raised letters, read from across the street: the text runs towards -X.
fn lettering(out: &mut Panels, glyph: fn(u8) -> [u8; 5], line: &str, x: f32, color: Paint) {
    const DOT: f32 = 0.032;
    let start = x + (line.len() * 6 - 1) as f32 * DOT * 0.5;
    for (i, c) in line.bytes().enumerate() {
        if c == b' ' {
            continue;
        }
        for (column, bits) in glyph(c).into_iter().enumerate() {
            let mut row = 0;
            while row < 7 {
                let run = (row..7).take_while(|r| bits & (1 << r) != 0).count();
                if run == 0 {
                    row += 1;
                    continue;
                }
                let left = start - (i * 6 + column) as f32 * DOT;
                let high = 2.14 - row as f32 * DOT;
                let low = high - run as f32 * DOT;
                let z = SHOP_FRONT - 0.165;
                out.quad(
                    [
                        Vec3::new(left, low, z),
                        Vec3::new(left - DOT, low, z),
                        Vec3::new(left - DOT, high, z),
                        Vec3::new(left, high, z),
                    ],
                    [color; 4],
                );
                row += run;
            }
        }
    }
}

fn front(arcade: &mut Arcade, unit: usize, glyph: fn(u8) -> [u8; 5]) {
    let (trade, name) = UNITS[unit];
    let x = centre(unit);
    let bronze = Vec3::new(0.13, 0.095, 0.075);
    let board = [
        Vec3::new(0.10, 0.12, 0.12),
        Vec3::new(0.15, 0.09, 0.075),
        Vec3::new(0.075, 0.10, 0.15),
    ][unit % 3];
    let shell = &mut arcade.shell;
    let mut frame = |dx: f32, y: f32, z: f32, size: [f32; 3], color: Vec3| {
        shell.solid(
            Vec3::new(x + dx, PAVEMENT_TOP + y, SHOP_FRONT + z),
            Vec3::from_array(size),
            color,
        );
    };
    frame(0., 1.91, -0.08, [5.5, 0.37, 0.16], board);
    let stone = Vec3::new(0.44, 0.37, 0.31);
    frame(3., 1.06, 0.05, [0.5, 2.12, 0.34], stone);
    frame(3., 0.12, 0., [0.58, 0.24, 0.42], stone * 0.6);
    if trade == Trade::Closed {
        // Interlocking slats: each catches light on top and shades below.
        for slat in 0..19 {
            let y = 0.05 + slat as f32 * 0.09;
            let steel = Vec3::splat(0.30 + 0.05 * vary(slat, unit, 3));
            frame(0., y + 0.03, 0.04, [5.5, 0.055, 0.05], steel);
            frame(0., y + 0.075, 0.07, [5.5, 0.035, 0.03], steel * 0.38);
        }
        frame(0., 0.05, -0.005, [5.5, 0.07, 0.06], bronze);
        frame(
            -1.1,
            1.1,
            0.005,
            [0.6, 0.82, 0.02],
            Vec3::new(0.62, 0.55, 0.42),
        );
        frame(
            -1.1,
            1.28,
            -0.008,
            [0.46, 0.3, 0.012],
            Vec3::new(0.36, 0.13, 0.09),
        );
        let dull = paint(Vec3::new(0.34, 0.31, 0.27));
        lettering(&mut arcade.shell, glyph, name, x, dull);
        return;
    }
    // The door swaps ends from unit to unit; glazing bars divide the rest.
    let side = if unit.is_multiple_of(2) { 1. } else { -1. };
    let head = HEAD - PAVEMENT_TOP;
    frame(-side * 0.62, 0.13, 0.03, [4.26, 0.26, 0.14], bronze);
    frame(0., head - 0.03, 0.03, [5.5, 0.06, 0.1], bronze);
    for bar in [-2.72, -1.35, 0., 1.35] {
        frame(side * bar, head * 0.5, 0.03, [0.055, head, 0.09], bronze);
    }
    let door = side * 2.1;
    for edge in [-0.55, 0.62] {
        frame(door + edge, head * 0.5, 0.03, [0.09, head, 0.1], bronze);
    }
    frame(door, 0.1, 0.03, [1.1, 0.2, 0.06], bronze);
    frame(
        door - side * 0.4,
        0.95,
        -0.06,
        [0.03, 0.55, 0.04],
        Vec3::splat(0.62),
    );
    let mut room = Room {
        x,
        out: &mut arcade.rooms,
    };
    let (sign, spill) = match trade {
        Trade::Cafe => {
            room.cafe(unit);
            ([1.25, 0.78, 0.36, 1.], Vec3::new(0.50, 0.29, 0.12))
        }
        Trade::Clothes => {
            room.clothes(unit);
            ([1.05, 0.98, 0.86, 1.], Vec3::new(0.40, 0.31, 0.21))
        }
        Trade::Gallery => {
            room.gallery(unit);
            ([0.72, 1.0, 1.1, 1.], Vec3::new(0.29, 0.33, 0.35))
        }
        Trade::Florist | Trade::Closed => {
            room.florist(unit);
            ([0.70, 1.05, 0.55, 1.], Vec3::new(0.31, 0.34, 0.18))
        }
    };
    lettering(&mut arcade.rooms, glyph, name, x, sign);
    let level = PAVEMENT_TOP + 0.008;
    arcade
        .glow
        .pool(Vec3::new(x, level, 20.2), 2.7, 0.98, spill * 0.9);
    reflection(&mut arcade.glints, x, 1.9, 5., spill * 1.5, unit);
}

/// A lamp's image in rippled water: one ribbon of uneven width that fades
/// towards the viewer. Stays on the asphalt, below the raised kerb.
fn reflection(out: &mut Panels, x: f32, half: f32, reach: f32, color: Vec3, seed: usize) {
    const STEPS: usize = 40;
    let row = |i: usize| {
        let t = i as f32 / STEPS as f32;
        let ripple = 0.62 + 0.38 * vary(i, 0, seed);
        let tint = color * (1. - t).powi(2) * (0.7 + 0.3 * vary(i, 1, seed));
        (ROAD.1 - 0.05 - t * reach, half * ripple, paint(tint))
    };
    for i in 0..STEPS {
        let ((z, w, lit), (next, v, faint)) = (row(i), row(i + 1));
        let at = |dx: f32, z: f32| Vec3::new(x + dx, 0.013, z);
        for side in [-1., 1.] {
            out.quad(
                [at(0., z), at(side * w, z), at(side * v, next), at(0., next)],
                [lit, [0.; 4], [0.; 4], faint],
            );
        }
    }
}

fn road(shell: &mut Panels) {
    let sky = light(Vec3::Y);
    // Tyres polish two tracks in each lane and leave the crown dull.
    let bands = [
        12.62, 13.0, 13.7, 14.5, 15.2, 15.9, 16.6, 17.4, 17.95, 18.285,
    ];
    for i in 0..60 {
        let x = (i as f32 - 30.) * 5.;
        for (j, pair) in bands.windows(2).enumerate() {
            let polish = [0.7, 1.12, 0.92, 1.12, 0.9, 1.12, 0.92, 1.12, 0.66][j];
            let tone = |k: usize| {
                let grain = 0.88 + 0.24 * vary(k, j, 17);
                paint(Vec3::new(0.088, 0.094, 0.112) * sky * polish * grain)
            };
            shell.quad(
                [
                    Vec3::new(x, 0., pair[1]),
                    Vec3::new(x + 5., 0., pair[1]),
                    Vec3::new(x + 5., 0., pair[0]),
                    Vec3::new(x, 0., pair[0]),
                ],
                [tone(i), tone(i + 1), tone(i + 1), tone(i)],
            );
        }
        let worn = 0.75 + 0.25 * vary(i, 0, 23);
        shell.solid(
            Vec3::new(x + 1., 0.003, 15.55),
            Vec3::new(2., 0.01, 0.1),
            Vec3::new(0.80, 0.52, 0.16) * worn,
        );
        for (z, deep) in [(12.745, 0.25), (18.42, 0.27)] {
            shell.solid(
                Vec3::new(x + 2.5, 0.045, z),
                Vec3::new(4.97, 0.13, deep),
                Vec3::new(0.44, 0.41, 0.39) * (0.9 + 0.2 * vary(i, 1, 29)),
            );
        }
    }
    let (near, far) = PAVEMENT;
    let deep = far - near;
    shell.solid(
        Vec3::new(0., 0.045, (near + far) * 0.5),
        Vec3::new(300., 0.12, deep),
        Vec3::new(0.15, 0.13, 0.12),
    );
    // Slabs sit a few millimetres proud, which leaves the joints dark.
    let wide = 1.25;
    let count = 160;
    for i in 0..count {
        for j in 0..3 {
            let stagger = if j == 1 { wide * 0.5 } else { 0. };
            let x = (i as f32 - count as f32 * 0.5) * wide + stagger;
            let z = near + j as f32 * deep / 3.;
            // Under the canopy the sky closes over.
            let tone = 0.9 + 0.2 * vary(i, j, 41) - 0.14 * j as f32;
            let color = paint(Vec3::new(0.36, 0.315, 0.27) * sky * tone);
            let (x1, z1) = (x + wide - 0.018, z + deep / 3. - 0.018);
            shell.quad(
                [
                    Vec3::new(x, PAVEMENT_TOP, z1),
                    Vec3::new(x1, PAVEMENT_TOP, z1),
                    Vec3::new(x1, PAVEMENT_TOP, z),
                    Vec3::new(x, PAVEMENT_TOP, z),
                ],
                [color; 4],
            );
        }
    }
}

pub(crate) fn build(glyph: fn(u8) -> [u8; 5]) -> Arcade {
    let mut arcade = Arcade::default();
    road(&mut arcade.shell);
    for unit in 0..UNITS.len() {
        front(&mut arcade, unit, glyph);
    }
    let shell = &mut arcade.shell;
    let stone = Vec3::new(0.44, 0.37, 0.31);
    // Close the first unit's open side and wall up the ends of the podium.
    shell.solid(
        Vec3::new(centre(0) - 3., 1.17, SHOP_FRONT + 0.05),
        Vec3::new(0.5, 2.12, 0.34),
        stone,
    );
    for side in [-1., 1.] {
        shell.solid(
            Vec3::new(side * 31.12, 1.13, 22.7),
            Vec3::new(1.76, 2.2, 3.),
            stone * 0.9,
        );
        shell.solid(
            Vec3::new(side * 30.22, 1.17, SHOP_BACK - 1.45),
            Vec3::new(0.04, 2.12, 2.7),
            stone * 0.5,
        );
    }
    // The canopy: a slim bronze tray with a batten to every metre.
    shell.solid(
        Vec3::new(0., 2.232, 19.96),
        Vec3::new(62., 0.09, 2.4),
        Vec3::new(0.15, 0.11, 0.085),
    );
    for i in -30..=30 {
        shell.solid(
            Vec3::new(i as f32, 2.17, 19.96),
            Vec3::new(0.09, 0.05, 2.3),
            Vec3::new(0.40, 0.23, 0.12),
        );
    }
    // Downlights between the battens wash the paving and the walkers' path.
    for i in -15..15 {
        let x = i as f32 * 2. + 1.5;
        arcade.rooms.block(
            Vec3::new(x, 2.18, 19.3),
            Vec3::new(0.14, 0.02, 0.14),
            [1.5, 1.12, 0.68, 1.],
        );
    }
    let metal = Vec3::new(0.10, 0.11, 0.13);
    for x in LAMP_XS {
        shell.solid(Vec3::new(x, 2.4, LAMP_Z), Vec3::new(0.11, 4.6, 0.11), metal);
        shell.solid(
            Vec3::new(x, 4.7, LAMP_Z - 0.6),
            Vec3::new(0.1, 0.09, 1.3),
            metal,
        );
        arcade.glow.block(
            Vec3::new(x, 4.63, LAMP_Z - 1.),
            Vec3::new(0.2, 0.05, 0.5),
            [1.6, 1.02, 0.5, 1.],
        );
        arcade.glow.pool(
            Vec3::new(x, 0.014, 16.3),
            4.6,
            1.9,
            Vec3::new(0.36, 0.215, 0.09),
        );
        reflection(
            &mut arcade.glints,
            x,
            0.3,
            5.4,
            Vec3::new(1.1, 0.68, 0.3),
            x.abs() as usize,
        );
    }
    // Bins and planters stand against the piers, clear of the walkers.
    for unit in 0..UNITS.len() {
        let x = centre(unit) + 3.;
        if unit.is_multiple_of(3) {
            shell.solid(Vec3::new(x, 0.51, 20.93), Vec3::new(0.34, 0.8, 0.2), metal);
        } else {
            shell.solid(
                Vec3::new(x, 0.32, 20.92),
                Vec3::new(0.62, 0.42, 0.24),
                stone * 0.7,
            );
            for i in 0..5 {
                let tall = 0.25 + 0.3 * vary(i, unit, 71);
                shell.solid(
                    Vec3::new(x - 0.24 + i as f32 * 0.12, 0.53 + tall * 0.5, 20.92),
                    Vec3::new(0.11, tall, 0.17),
                    Vec3::new(0.11, 0.22, 0.09) * (0.8 + 0.5 * vary(i, unit, 72)),
                );
            }
        }
    }
    arcade
}

#[cfg(test)]
mod tests {
    use super::super::FOOTPATH;
    use super::super::panels::tests::triangles;
    use super::*;

    fn letters(_: u8) -> [u8; 5] {
        [0b111_1111, 0b000_1001, 0, 0b100_0001, 0b111_1111]
    }

    #[test]
    fn neighbours_trade_differently_and_some_are_closed() {
        assert!(UNITS.windows(2).all(|pair| pair[0].0 != pair[1].0));
        let count = |trade| UNITS.iter().filter(|unit| unit.0 == trade).count();
        for trade in [Trade::Cafe, Trade::Clothes, Trade::Gallery, Trade::Florist] {
            assert_eq!(count(trade), 2);
        }
        assert_eq!(count(Trade::Closed), 2);
        assert!((centre(0) + centre(UNITS.len() - 1)).abs() < 0.001);
        // Lettering fits the board and stays in the sign font's alphabet.
        for (_, name) in UNITS {
            assert!((name.len() * 6) as f32 * 0.032 < 5.);
            assert!(
                name.bytes()
                    .all(|c| c == b' ' || c.is_ascii_uppercase() || c.is_ascii_digit())
            );
        }
    }

    #[test]
    fn nothing_stands_in_the_walkers_way() {
        let arcade = build(letters);
        let [near, far] = FOOTPATH;
        for panels in [&arcade.shell, &arcade.rooms] {
            for p in &panels.points {
                let inside = p[2] > near - 0.35 && p[2] < far + 0.35;
                let headroom = p[1] > PAVEMENT_TOP + 0.05 && p[1] < PAVEMENT_TOP + 1.95;
                assert!(!(inside && headroom), "{p:?} blocks the footpath");
            }
        }
    }

    #[test]
    fn signs_road_and_paving_face_the_viewer() {
        let arcade = build(letters);
        for (at, normal) in triangles(&arcade.rooms) {
            if (at.z - (SHOP_FRONT - 0.165)).abs() < 0.0001 {
                assert!(normal.z < 0.);
            }
        }
        for (at, normal) in triangles(&arcade.shell) {
            if at.y == 0. {
                assert!(normal.y > 0.);
            }
        }
    }

    #[test]
    fn reflections_stay_on_the_asphalt() {
        let arcade = build(letters);
        for p in &arcade.glints.points {
            assert!((ROAD.0..ROAD.1).contains(&p[2]));
        }
        assert!(arcade.shell.points.len() + arcade.rooms.points.len() < 90_000);
        assert!(
            arcade
                .shell
                .colors
                .iter()
                .flatten()
                .all(|c| (0. ..=1.).contains(c))
        );
    }
}
