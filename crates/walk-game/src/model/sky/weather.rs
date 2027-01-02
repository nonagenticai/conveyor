//! Exposure for a low sun behind the glass. Mix energy in linear RGB so
//! the last warm daylight can coexist with the cooler light from town.

use super::{add, mix, scale};

#[derive(Debug, PartialEq)]
pub struct Daylight {
    pub sun_lux: f32,
    pub reflections: f32,
    /// Per-channel flux of each broad window light, in linear RGB.
    pub window: [f32; 3],
}

/// Fog adds `colour x lux x exposure` around the sun, so a colour chosen by
/// eye is some thirty times too bright at noon and too dim by night. Return
/// the colour that scatters exactly `target` at this sun's strength.
pub fn inscatter(target: [f32; 3], sun_lux: f32) -> [f32; 3] {
    // `Exposure::EV100_BLENDER`, as pinned by the camera.
    let exposure = 1. / (1.2 * 9.7_f32.exp2());
    scale(target, 1. / (sun_lux * exposure).max(0.01))
}

pub fn daylight(night: f32, rain: f32) -> Daylight {
    let direct = (1. - night) * (1. - 0.86 * rain);
    // The dry street contributes less than the wet one at night, when
    // reflections from its paving carry light up into the glass.
    let sunset = scale([1., 0.54, 0.24], 24_000. * direct);
    let clouds = scale([0.47, 0.72, 1.], 15_000. * rain);
    let city = scale([0.26, 0.47, 1.], 9_000. + 4_000. * rain);
    Daylight {
        sun_lux: 1_500. + 30_500. * direct * (1. - night),
        reflections: (1. - 0.62 * night) * (1. - 0.34 * rain),
        window: mix(add(sunset, clouds), city, night),
    }
}

/// Water on the outside of the glazing. The beads cling to the pane while
/// larger drops leave a thin trail. Only airborne drops follow the wind.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RainLayer {
    Beads,
    Runoff,
    Air { speed: f32 },
}

impl RainLayer {
    /// Offset in texture repeats. Integrate the gust analytically so direction
    /// changes stay continuous across both texture wraps and long frames.
    pub fn offset(self, seconds: f32) -> [f32; 2] {
        let (x, y) = match self {
            Self::Beads => return [0.; 2],
            Self::Runoff => (0., 0.058 * seconds + 0.016 * (seconds * 3.).sin()),
            Self::Air { speed } => {
                let fall = speed * seconds;
                (0.18 * fall + 0.07 * (1.3 * seconds).sin(), fall)
            }
        };
        [-x.fract(), -y.fract()]
    }

    /// The glass catches warm light from the interior against the cooler
    /// night sky. A light shower has to collect before the drops start to run.
    pub fn tint(self, night: f32, wet: f32) -> [f32; 4] {
        let (evening, coverage) = match self {
            Self::Air { .. } => ([0.50, 0.68, 0.98], wet),
            Self::Beads => ([1., 0.84, 0.63], wet),
            Self::Runoff => ([1., 0.84, 0.63], wet * wet),
        };
        let [r, g, b] = mix([0.76, 0.88, 1.], evening, night);
        [r, g, b, coverage]
    }
}

pub const RUNOFF_SIZE: u32 = 256;

/// A sparse, seamless tile. Each drop has a shadowed crown and a bright
/// lower lip. Stagger the heads so the trails don't form horizontal bands.
pub fn runoff() -> Vec<u8> {
    let size = RUNOFF_SIZE as i32;
    let mut tile = vec![0; (size * size * 4) as usize];
    let mut paint = |x: i32, y: i32, shade: u8, alpha: u8| {
        let i = (y.rem_euclid(size) * size + x.rem_euclid(size)) as usize * 4;
        tile[i..i + 4].copy_from_slice(&[shade, shade, shade, alpha]);
    };
    for (x, y, length) in [
        (9, 23, 55),
        (31, 126, 21),
        (58, 84, 33),
        (75, 235, 62),
        (110, 108, 51),
        (129, 188, 19),
        (162, 46, 37),
        (173, 151, 59),
        (206, 93, 26),
        (231, 210, 41),
        (242, 4, 17),
    ] {
        for step in 1..length {
            let fade = (length - step) as f32 / length as f32;
            let drift = (1.6 * (step as f32 * 0.15).sin()).round() as i32;
            paint(x + drift, y - step, 228, (fade * 126.) as u8);
            paint(x + drift + 1, y - step, 52, (fade * 91.) as u8);
        }
        for dy in -3..=3 {
            for dx in -2..=2 {
                let radius = 2 * dx * dx + dy * dy;
                if radius <= 10 {
                    paint(
                        x + dx,
                        y + dy,
                        if dy < 0 { 32 } else { 255 },
                        (72 + 18 * radius) as u8,
                    );
                }
            }
        }
    }
    tile
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::sky::SkyFade;

    #[test]
    fn rain_moves_with_the_wind_only_until_it_hits_the_glass() {
        let airborne = RainLayer::Air { speed: 1.58 };
        assert_eq!(RainLayer::Beads.offset(2.), [0., 0.]);
        let [x, y] = RainLayer::Runoff.offset(0.5);
        assert_eq!(x, 0.);
        assert!(y < 0. && y > airborne.offset(0.5)[1]);
        assert!(airborne.offset(0.5)[0] < 0.);
        for layer in [RainLayer::Beads, RainLayer::Runoff, airborne] {
            assert_eq!(layer.tint(1., 0.)[3], 0.);
            assert_eq!(layer.tint(1., 1.)[3], 1.);
        }
        assert!(RainLayer::Runoff.tint(1., 0.5)[3] < RainLayer::Beads.tint(1., 0.5)[3]);
        assert!(RainLayer::Beads.tint(1., 1.)[0] > airborne.tint(1., 1.)[0]);
    }

    #[test]
    fn runoff_wraps_and_leaves_the_view_open() {
        let tile = runoff();
        let size = RUNOFF_SIZE as usize;
        assert_eq!(tile.len(), size * size * 4);
        let wet = |row: &[u8]| row.chunks_exact(4).filter(|pixel| pixel[3] > 0).count();
        assert!(wet(&tile[..size * 4]) > 0);
        assert!(wet(&tile[tile.len() - size * 4..]) > 0);
        assert!(wet(&tile) < size * size / 20);
    }

    #[test]
    fn cloud_cover_softens_glints_and_cools_the_glazing() {
        let clear = daylight(0., 0.);
        let rain = daylight(0., 1.);
        assert_eq!(clear.sun_lux, 32_000.);
        assert_eq!(clear.reflections, 1.);
        assert!(clear.window[0] > clear.window[2]);
        assert!(rain.window[0] < rain.window[2]);
        assert!(rain.sun_lux < clear.sun_lux / 5.);
        assert!(rain.reflections < clear.reflections);
    }

    #[test]
    fn haze_scatters_the_same_light_under_any_sun() {
        for lux in [1_500., 5_770., 32_000.] {
            let color = inscatter([0.5, 0.25, 0.1], lux);
            let seen = color[0] * lux / (1.2 * 9.7_f32.exp2());
            assert!((seen - 0.5).abs() < 0.0001);
        }
        assert!(inscatter([1.; 3], 0.)[0].is_finite());
    }

    #[test]
    fn wet_streets_brighten_the_night_fill_without_restoring_the_sun() {
        let dry = daylight(1., 0.);
        let wet = daylight(1., 1.);
        assert_eq!(dry.sun_lux, wet.sun_lux);
        assert!(wet.window[2] > dry.window[2]);
        assert!(wet.reflections < dry.reflections);
    }

    #[test]
    fn reversing_both_fades_retraces_the_same_exposure() {
        let mut sky = SkyFade::default();
        sky.toggle();
        sky.advance(0.6);
        let before = daylight(sky.blend(), sky.blend());
        sky.advance(0.6);
        sky.toggle();
        sky.advance(0.6);
        assert_eq!(daylight(sky.blend(), sky.blend()), before);
        sky.advance(1.);
        assert_eq!(daylight(sky.blend(), sky.blend()), daylight(0., 0.));
    }
}
