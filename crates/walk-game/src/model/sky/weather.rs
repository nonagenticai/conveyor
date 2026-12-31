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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::sky::SkyFade;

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
