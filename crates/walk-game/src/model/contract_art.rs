//! Illustrations for the contract board, drawn from signed distances at boot
//! like the rest of the generated art. Every image is original and twice its
//! logical size, so it stays sharp on dense displays.
use bevy_math::Vec2;

/// Straight-alpha sRGB pixels.
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

type Ink = [f32; 3];

const fn hex(rgb: u32) -> Ink {
    [
        ((rgb >> 16) & 255) as f32 / 255.,
        ((rgb >> 8) & 255) as f32 / 255.,
        (rgb & 255) as f32 / 255.,
    ]
}

const NIGHT: Ink = hex(0x121829);
const DEEP: Ink = hex(0x0b0f1c);
const CYAN: Ink = hex(0x5fe3f0);
const ROSE: Ink = hex(0xff5fae);
const GOLD: Ink = hex(0xffb765);
const MINT: Ink = hex(0x74efb0);
const WHITE: Ink = [1.; 3];

fn mix(a: Ink, b: Ink, t: f32) -> Ink {
    let t = t.clamp(0., 1.);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// A drawing surface measured in its own pixels.
struct Easel {
    size: Vec2,
    px: Vec<[f32; 4]>,
}

impl Easel {
    fn new(width: u32, height: u32) -> Self {
        Self {
            size: Vec2::new(width as f32, height as f32),
            px: vec![[0.; 4]; (width * height) as usize],
        }
    }

    /// Composite an ink and alpha chosen per pixel over what is there.
    fn wash(&mut self, paint: impl Fn(Vec2) -> (Ink, f32)) {
        let width = self.size.x as usize;
        for (i, px) in self.px.iter_mut().enumerate() {
            let p = Vec2::new((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
            let (ink, alpha) = paint(p);
            let alpha = alpha.clamp(0., 1.);
            if alpha <= 0. {
                continue;
            }
            let under = px[3] * (1. - alpha);
            let total = alpha + under;
            for c in 0..3 {
                px[c] = (ink[c] * alpha + px[c] * under) / total;
            }
            px[3] = total;
        }
    }

    fn fill(&mut self, ink: Ink, shape: impl Fn(Vec2) -> f32) {
        self.wash(|p| (ink, 0.5 - shape(p)));
    }

    /// A soft halo that fades over `reach` pixels outside the shape.
    fn glow(&mut self, ink: Ink, strength: f32, reach: f32, shape: impl Fn(Vec2) -> f32) {
        self.wash(|p| (ink, strength * (-shape(p).max(0.) / reach).exp()));
    }

    fn finish(self) -> Picture {
        Picture {
            width: self.size.x as u32,
            height: self.size.y as u32,
            data: self
                .px
                .iter()
                .flatten()
                .map(|v| (v.clamp(0., 1.) * 255.).round() as u8)
                .collect(),
        }
    }
}

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn disc(p: Vec2, centre: Vec2, radius: f32) -> f32 {
    p.distance(centre) - radius
}

fn oval(p: Vec2, centre: Vec2, radii: Vec2) -> f32 {
    (((p - centre) / radii).length() - 1.) * radii.min_element()
}

fn slab(p: Vec2, centre: Vec2, half: Vec2, round: f32) -> f32 {
    let q = (p - centre).abs() - half + round;
    q.max(Vec2::ZERO).length() + q.max_element().min(0.) - round
}

fn stroke(p: Vec2, a: Vec2, b: Vec2, width: f32) -> f32 {
    let (d, line) = (p - a, b - a);
    let t = (d.dot(line) / line.length_squared()).clamp(0., 1.);
    d.distance(line * t) - width
}

/// Exact distance to a closed polygon, negative inside.
fn polygon(p: Vec2, points: &[Vec2]) -> f32 {
    let mut nearest = f32::MAX;
    let mut inside = false;
    let mut b = points[points.len() - 1];
    for &a in points {
        nearest = nearest.min(stroke(p, a, b, 0.));
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        b = a;
    }
    if inside { -nearest } else { nearest }
}

/// The neon frame, for nine-slice scaling. [`FRAME_SLICE`] covers its corners.
pub const FRAME_SLICE: f32 = 84.;

pub fn frame() -> Picture {
    let mut easel = Easel::new(256, 256);
    let half = 116.;
    // Long cuts top left and bottom right, short ones on the other diagonal.
    let edge = move |p: Vec2| {
        let q = p - Vec2::splat(128.);
        let cut = if q.x * q.y > 0. { 52. } else { 18. };
        let corner = (q.x.abs() + q.y.abs() - 2. * half + cut) * std::f32::consts::FRAC_1_SQRT_2;
        (q.abs().max_element() - half).max(corner)
    };
    let neon = |p: Vec2| mix(CYAN, ROSE, ((p.x + p.y) / 512. - 0.52) * 3.2);
    easel.wash(|p| {
        let depth = p.y / 256.;
        (mix(hex(0x101a2c), DEEP, depth), (0.5 - edge(p)) * 0.95)
    });
    easel.wash(|p| (neon(p), 0.34 * (-edge(p).abs() / 5.).exp()));
    easel.wash(|p| (neon(p), 2. - edge(p).abs()));
    // A second keyline inside the glass gives the frame its bevel.
    easel.wash(|p| (neon(p), (1.2 - (edge(p) + 9.).abs()) * 0.38));
    easel.finish()
}

/// Tinted by the UI, so the drawing is white.
pub fn star() -> Picture {
    let mut easel = Easel::new(64, 64);
    let points: [Vec2; 10] = std::array::from_fn(|i| {
        let angle = i as f32 * std::f32::consts::PI / 5.;
        let radius = if i % 2 == 0 { 28. } else { 12. };
        v(32. + radius * angle.sin(), 34. - radius * angle.cos())
    });
    easel.glow(WHITE, 0.28, 3., |p| polygon(p, &points));
    easel.wash(|p| {
        let shade = if (p.x - 32.) * (p.y - 34.) > 0. {
            0.8
        } else {
            1.
        };
        ([shade; 3], 0.5 - polygon(p, &points))
    });
    easel.finish()
}

/// A round pin head with a cast shadow. Tinted by the UI.
pub fn pin() -> Picture {
    let mut easel = Easel::new(48, 48);
    easel.glow([0.; 3], 0.55, 3.5, |p| oval(p, v(27., 30.), v(12., 10.)));
    easel.wash(|p| {
        let light = 1.05 - p.distance(v(18., 15.)) / 34.;
        ([light.clamp(0.35, 1.); 3], 0.5 - disc(p, v(22., 21.), 14.))
    });
    easel.fill(WHITE, |p| disc(p, v(18., 16.), 4.));
    easel.finish()
}

fn skyline(easel: &mut Easel, base: f32, ink: Ink) {
    let width = easel.size.x;
    easel.wash(|p| {
        let block = (p.x / width * 9.).floor();
        let top = base - 14. - 34. * (block * 2.7).sin().abs();
        let window = (p.x % 9. - 4.5).abs() < 1.4 && (p.y % 11. - 5.5).abs() < 2.;
        let lit = window && (block + (p.y / 11.).floor()) % 3. == 0.;
        (if lit { GOLD } else { ink }, p.y - top)
    });
}

/// The planner in the user story: headset, tinted glasses, evening skyline.
pub fn portrait() -> Picture {
    let mut easel = Easel::new(184, 232);
    let tall = easel.size.y;
    easel.wash(|p| {
        let t = p.y / tall;
        let sky = mix(hex(0x2b2f6b), hex(0xe2608f), t * 1.5);
        (mix(sky, GOLD, (t - 0.55) * 2.), 1.)
    });
    easel.fill(hex(0xffd9a0), |p| disc(p, v(142., 92.), 26.));
    skyline(&mut easel, 178., hex(0x3a2a5c));

    let hair = hex(0x231a30);
    let skin = hex(0xc98a63);
    let shade = hex(0x9a5c49);
    // Back hair, neck and jacket.
    easel.fill(hair, |p| oval(p, v(90., 88.), v(50., 58.)));
    easel.fill(shade, |p| slab(p, v(92., 162.), v(19., 30.), 8.));
    let jacket = [
        v(-4., 240.),
        v(8., 196.),
        v(66., 172.),
        v(92., 196.),
        v(120., 172.),
        v(176., 194.),
        v(192., 240.),
    ];
    easel.fill(hex(0x1c2a45), |p| polygon(p, &jacket));
    easel.fill(hex(0x2e4468), |p| {
        polygon(p, &[v(66., 170.), v(92., 200.), v(74., 232.), v(48., 180.)])
    });
    easel.fill(hex(0x25385a), |p| {
        polygon(
            p,
            &[v(120., 170.), v(92., 200.), v(110., 232.), v(138., 180.)],
        )
    });
    easel.fill(CYAN, |p| stroke(p, v(92., 202.), v(92., 240.), 1.3));

    // The face, with one hard shadow plane away from the sun.
    let face = [
        v(54., 72.),
        v(66., 48.),
        v(94., 40.),
        v(122., 50.),
        v(132., 76.),
        v(129., 116.),
        v(114., 142.),
        v(95., 152.),
        v(76., 144.),
        v(60., 120.),
    ];
    easel.fill(skin, |p| polygon(p, &face) - 3.);
    easel.fill(shade, |p| {
        let plane = [
            v(48., 60.),
            v(74., 52.),
            v(70., 96.),
            v(80., 126.),
            v(92., 158.),
            v(48., 146.),
        ];
        (polygon(p, &face) - 3.).max(polygon(p, &plane))
    });
    easel.fill(hex(0xe5ac7c), |p| {
        polygon(
            p,
            &[v(116., 104.), v(128., 98.), v(125., 114.), v(114., 120.)],
        )
    });
    easel.fill(shade, |p| {
        polygon(p, &[v(97., 92.), v(105., 114.), v(92., 114.)])
    });
    easel.fill(hex(0x7b3344), |p| {
        polygon(
            p,
            &[v(84., 128.), v(97., 125.), v(111., 127.), v(98., 133.)],
        )
    });

    // Swept fringe over the forehead.
    let fringe = [
        v(46., 92.),
        v(44., 58.),
        v(66., 32.),
        v(100., 26.),
        v(130., 40.),
        v(140., 74.),
        v(134., 86.),
        v(122., 62.),
        v(88., 58.),
        v(62., 68.),
        v(56., 96.),
    ];
    easel.fill(hair, |p| polygon(p, &fringe) - 1.);
    for (a, b) in [
        (v(66., 44.), v(104., 36.)),
        (v(72., 51.), v(118., 46.)),
        (v(56., 62.), v(64., 48.)),
    ] {
        easel.fill(hex(0x58407a), |p| stroke(p, a, b, 1.3));
    }

    // Glasses pick up the board's two neon colours.
    let lenses = [
        [v(60., 82.), v(91., 82.), v(88., 101.), v(68., 103.)],
        [v(100., 82.), v(132., 81.), v(126., 102.), v(106., 102.)],
    ];
    easel.fill(DEEP, |p| stroke(p, v(56., 83.), v(133., 82.), 2.2));
    for lens in &lenses {
        easel.fill(DEEP, |p| polygon(p, lens) - 2.5);
        easel.wash(|p| {
            let sheen = mix(hex(0x31386f), ROSE, (p.y - 84.) / 24.);
            let streak = ((p.x + p.y) % 34. - 8.).abs() < 3.;
            (if streak { CYAN } else { sheen }, 0.5 - polygon(p, lens))
        });
    }

    // Headset: band, cup and microphone.
    easel.wash(|p| {
        let ring = (oval(p, v(91., 90.), v(55., 68.))).abs() - 3.6;
        (hex(0x10131f), if p.y < 92. { 0.5 - ring } else { 0. })
    });
    easel.fill(hex(0x10131f), |p| slab(p, v(45., 98.), v(10., 19.), 7.));
    easel.fill(CYAN, |p| slab(p, v(43., 98.), v(3., 10.), 3.));
    easel.fill(hex(0x10131f), |p| stroke(p, v(47., 114.), v(58., 138.), 2.));
    easel.fill(hex(0x10131f), |p| stroke(p, v(58., 138.), v(78., 142.), 2.));
    easel.fill(ROSE, |p| slab(p, v(82., 142.), v(7., 4.), 4.));
    // Rim light from the low sun.
    easel.wash(|p| {
        let rim = (polygon(p, &face) - 1.).abs() - 1.2;
        (
            GOLD,
            if p.x > 118. && p.y > 74. {
                0.6 - rim
            } else {
                0.
            },
        )
    });
    easel.finish()
}

/// The evidence photograph for one scenario: a desk after dark, with the
/// outcome drawn on its screen.
pub fn photo(scenario: usize) -> Picture {
    let mut easel = Easel::new(256, 176);
    let accent = [CYAN, ROSE, GOLD, MINT][scenario % 4];
    easel.wash(|p| {
        let glow = 1. - (p.distance(v(128., 74.)) / 170.);
        (mix(NIGHT, mix(NIGHT, accent, 0.42), glow), 1.)
    });
    // Window blinds behind the desk.
    easel.wash(|p| {
        let slat = p.y % 13. < 7. && (p.x < 58. || p.x > 206.) && p.y < 100.;
        (mix(accent, ROSE, 0.4), if slat { 0.16 } else { 0. })
    });
    easel.fill(hex(0x2a2138), |p| 134. - p.y);
    easel.fill(mix(hex(0x2a2138), accent, 0.4), |p| (p.y - 135.).abs() - 1.);
    easel.glow(accent, 0.3, 16., |p| slab(p, v(128., 70.), v(70., 44.), 6.));
    easel.fill(hex(0x080b14), |p| slab(p, v(128., 122.), v(9., 16.), 1.));
    easel.fill(hex(0x080b14), |p| slab(p, v(128., 137.), v(34., 4.), 3.));
    easel.fill(hex(0x080b14), |p| slab(p, v(128., 70.), v(71., 46.), 7.));
    easel.wash(|p| {
        let scan = if p.y % 4. < 1.4 { 0.05 } else { 0.13 };
        (
            mix(hex(0x0d1a2b), accent, scan),
            0.5 - slab(p, v(128., 70.), v(65., 40.), 4.),
        )
    });
    // Keyboard and mug.
    easel.fill(hex(0x151a29), |p| slab(p, v(122., 158.), v(54., 8.), 4.));
    easel.wash(|p| {
        let key = p.x % 9. > 2. && p.y % 6. > 2.;
        let inside = slab(p, v(122., 158.), v(49., 5.), 1.) < 0.;
        (
            mix(NIGHT, accent, 0.55),
            if key && inside { 0.8 } else { 0. },
        )
    });
    easel.fill(mix(accent, WHITE, 0.25), |p| {
        let cup = slab(p, v(212., 144.), v(10., 13.), 3.);
        cup.min((disc(p, v(223., 143.), 7.)).abs() - 2.)
    });
    match scenario % 4 {
        // An open workspace: sidebar, project rows and a tick.
        0 => {
            easel.fill(mix(NIGHT, CYAN, 0.45), |p| {
                slab(p, v(78., 70.), v(10., 32.), 2.)
            });
            for row in 0..3 {
                let y = 48. + row as f32 * 13.;
                easel.fill(mix(NIGHT, CYAN, 0.7), |p| {
                    slab(p, v(120., y), v(24. - row as f32 * 5., 3.), 3.)
                });
            }
            easel.fill(MINT, |p| disc(p, v(166., 76.), 19.));
            easel.fill(DEEP, |p| {
                stroke(p, v(157., 77.), v(164., 84.), 2.8).min(stroke(
                    p,
                    v(164., 84.),
                    v(176., 69.),
                    2.8,
                ))
            });
        }
        // The form again: a masked field and a cross.
        1 => {
            easel.fill(ROSE, |p| slab(p, v(120., 58.), v(44., 11.), 4.).abs() - 1.5);
            for dot in 0..5 {
                let x = 88. + dot as f32 * 12.;
                easel.fill(WHITE, |p| disc(p, v(x, 58.), 3.));
            }
            easel.fill(ROSE, |p| {
                stroke(p, v(156., 80.), v(172., 96.), 3.4).min(stroke(
                    p,
                    v(172., 80.),
                    v(156., 96.),
                    3.4,
                ))
            });
            easel.fill(mix(NIGHT, ROSE, 0.6), |p| {
                slab(p, v(106., 88.), v(30., 7.), 4.)
            });
        }
        // A padlock.
        2 => {
            easel.fill(GOLD, |p| {
                let shackle = slab(p, v(128., 58.), v(14., 20.), 14.).abs() - 3.6;
                shackle.max(p.y - 68.)
            });
            easel.fill(GOLD, |p| slab(p, v(128., 82.), v(25., 19.), 5.));
            easel.fill(DEEP, |p| {
                disc(p, v(128., 78.), 5.).min(stroke(p, v(128., 80.), v(128., 91.), 2.2))
            });
        }
        // A stopped clock.
        _ => {
            easel.fill(MINT, |p| disc(p, v(128., 70.), 28.).abs() - 3.);
            for tick in 0..12 {
                let (sin, cos) = (tick as f32 * std::f32::consts::TAU / 12.).sin_cos();
                let at = v(128. + 21. * sin, 70. - 21. * cos);
                easel.fill(MINT, |p| disc(p, at, 1.6));
            }
            easel.fill(WHITE, |p| {
                stroke(p, v(128., 70.), v(128., 54.), 2.4).min(stroke(
                    p,
                    v(128., 70.),
                    v(140., 77.),
                    2.4,
                ))
            });
        }
    }
    // Lens vignette.
    easel.wash(|p| {
        let edge = p.distance(v(128., 88.)) / 156.;
        (DEEP, (edge - 0.62) * 1.1)
    });
    easel.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alpha(picture: &Picture, x: u32, y: u32) -> u8 {
        picture.data[((y * picture.width + x) * 4 + 3) as usize]
    }

    #[test]
    fn pictures_are_complete_and_photographs_are_opaque_and_distinct() {
        for picture in [frame(), star(), pin(), portrait()] {
            let pixels = (picture.width * picture.height * 4) as usize;
            assert_eq!(picture.data.len(), pixels);
        }
        let photos = [0, 1, 2, 3].map(photo);
        for (i, a) in photos.iter().enumerate() {
            assert!(a.data.chunks(4).all(|px| px[3] == 255));
            assert!(photos[i + 1..].iter().all(|b| a.data != b.data));
        }
    }

    #[test]
    fn the_frame_cuts_its_corners_inside_the_slice() {
        let frame = frame();
        let last = frame.width - 1;
        let slice = FRAME_SLICE as u32;
        assert!(alpha(&frame, 128, 128) > 200);
        assert!(alpha(&frame, 24, 24) < 60 && alpha(&frame, last - 24, last - 24) < 60);
        assert!(alpha(&frame, last - 24, 24) > 200);
        // Stretched sides must be straight, or the cut would smear.
        for inset in 0..slice {
            assert_eq!(
                alpha(&frame, slice, inset),
                alpha(&frame, last - slice, inset)
            );
        }
        assert!(2. * FRAME_SLICE < frame.width as f32);
    }
}
