//! Facial poses for the two demo skins. The mouth follows the same silent
//! conversational beats as the hands. No audio or message content is sampled.
use super::{Gaze, Vec2, pulse};

#[derive(Default)]
pub struct Face {
    pub blink: f32,
    glance: Vec2,
    pub brow: f32,
    pub smile: f32,
    pub jaw: f32,
    /// Positive values bring the corners together and forward; negative
    /// values spread them. This is independent of smiling.
    pub rounding: f32,
    pub brow_tilt: f32,
    /// How far the open lids rest over the iris. An eye held wide open with
    /// white above it reads as a stare, whatever the rest of the face does.
    pub ease: f32,
}

/// Fixational drift between the larger glances: a new, tiny offset a few
/// times a second, held still in between. Under one degree either way.
fn tremor(clock: f32, seed: usize) -> Vec2 {
    let beat = clock * 2.3 + (seed % 251) as f32 * 0.37;
    let step = |n: f32| {
        let noise = |k: f32| ((n * k + (seed % 97) as f32).sin() * 4375.85).fract();
        Vec2::new(noise(12.99), noise(78.23) * 0.6) * 0.013
    };
    let n = beat.floor();
    // Unequal holds, so the eyes never tick like a clock.
    let hold = 0.25 + 0.5 * (n * 7.31).sin().abs();
    if beat - n < hold {
        step(n)
    } else {
        step(n + 0.5)
    }
}

impl Face {
    /// The cheek pushes the lower lid up before the upper lid follows.
    /// A full blink always closes to the same point, even mid-smile.
    pub fn lower_lid(&self) -> f32 {
        self.blink + (1. - self.blink) * (self.smile * 0.37 + self.ease * 0.25)
    }

    pub fn upper_lid(&self) -> f32 {
        self.blink + (1. - self.blink) * (self.smile * 0.085 + self.ease)
    }

    /// Small paired fixations, with opposite inward yaw for near targets.
    pub fn eye(&self, gaze: &Gaze, side: f32) -> Vec2 {
        let aim = gaze.eyes + self.glance - Vec2::X * side * gaze.convergence;
        aim.clamp(Vec2::new(-0.31, -0.19), Vec2::new(0.31, 0.22))
    }

    pub fn sample(
        clock: f32,
        seed: usize,
        greeting: f32,
        attention: f32,
        turn: f32,
        walker: bool,
    ) -> Self {
        // Vary the interval and phase independently. Close faster than we open.
        let span = 10.8 + (seed % 31) as f32 * 0.1;
        let phase = (clock / span + ((seed >> 5) % 997) as f32 / 997.).fract();
        let lid = |start: f32| {
            let t = (phase - start) * span;
            let x = (t / 0.075).min((0.215 - t) / 0.115).clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let blink = lid(0.08) + lid(0.44) + lid(0.69);
        let beat = (turn - 1.6).max(0.) % 8.6;
        let phrase = if walker {
            pulse(beat, 4.9, 6.) + pulse(beat, 6., 6.85)
        } else {
            pulse(turn, 0.24, 1.45) + pulse(beat, 1., 2.35) + pulse(beat, 2.45, 4.)
        };
        // Keep the shared turn boundaries, but vary articulation and the
        // delay between noticing a gesture and returning a smile.
        let character = ((seed >> 3) % 17) as f32 / 16.;
        let syllable =
            0.55 + 0.32 * (turn * (23. + 5. * character)).sin() + 0.13 * (turn * 41.).cos();
        let reply = beat - character * 0.26;
        let (listen, acknowledge, glance_down) = if walker {
            (
                pulse(reply, 1.15, 2.45),
                pulse(reply, 3.1, 4.65),
                pulse(beat, 1.85, 2.8),
            )
        } else {
            (
                pulse(reply, 4.75, 5.9),
                pulse(reply, 5.65, 7.38),
                pulse(beat, 4.9, 5.8),
            )
        };
        // Hold each fixation still between short saccades. Look down more
        // often at rest, and between the eyes and mouth during a visit.
        let t = phase * span;
        let hold = |start: f32, duration: f32| {
            let x = ((t - start).min(start + duration - t) / 0.085).clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let sign = if seed.is_multiple_of(2) { 1. } else { -1. };
        let glance = Vec2::new(
            sign * (hold(0.9, 1.1) - hold(3.2, 0.8) + hold(6.7, 0.55) - hold(9., 1.3)),
            hold(2.4, 0.65) + hold(5.3, 1.15) + hold(8., 0.45),
        ) * Vec2::new(0.16 - 0.13 * attention, 0.12 - 0.06 * attention);
        // Eyes lead the listening head dip. Brows lift first, then relax
        // as the mouth corners lift on the answering nod.
        let warmth = 0.72 + 0.28 * character;
        let glance = glance + tremor(clock, seed) * (1. - blink);
        // The upper lid rides down with the eye and lifts with the brow. A
        // slow drift keeps a resting face from setting like a mask.
        let drift = (clock * 0.31 + character * 6.).sin();
        let ease = (0.17 + 0.03 * drift + 0.9 * glance.y.max(0.)) * (1. - 0.45 * greeting)
            - 0.05 * attention;
        let content = (0.13 + 0.05 * (clock * 0.23 + character * 9.).sin()) * (1. - attention);
        let smile = 0.19 + 0.61 * pulse(turn, 0., 2.) + 0.62 * acknowledge;
        // Shape the corners slightly ahead of each syllable. Suppress the
        // spread on a broad smile to keep the cheeks within the skin.
        let rounded = (turn * (12. + character * 3.) + 0.65).sin();
        let rounding = attention * phrase * rounded * (0.65 + 0.35 * syllable);
        Self {
            rounding,
            brow_tilt: sign * (0.035 * attention * listen + 0.018 * greeting),
            glance: glance + Vec2::Y * (0.085 * glance_down * attention),
            blink,
            jaw: phrase * syllable * attention,
            smile: (warmth * (content + greeting * 0.85 + attention * smile)).min(1.),
            ease: ease.clamp(0.04, 0.3),
            brow: (0.05 * drift.max(0.)
                + greeting
                + attention * (0.12 + 0.74 * phrase + 0.81 * listen))
                .min(1.),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blinks_close_and_release_independently_of_the_conversation() {
        let sample = |t, seed| Face::sample(t, seed, 0., 0., 0., false);
        assert!(sample(0.95, 0).blink > 0.99);
        assert_eq!(sample(1.1, 0).blink, 0.);
        assert_eq!(sample(0.95, 3456).blink, 0.);
        assert_eq!(sample(0.95, 0).jaw, 0.);
    }

    #[test]
    fn only_one_partner_articulates_and_leaving_resets_the_mouth() {
        let mut peaks = [0_f32; 2];
        for i in 0..2000 {
            let t = i as f32 / 100.;
            let pair = [false, true].map(|walker| Face::sample(t, 11, 0., 1., t, walker).jaw);
            assert_eq!(pair[0] * pair[1], 0.);
            for j in 0..2 {
                assert!((0.0..=1.).contains(&pair[j]));
                peaks[j] = peaks[j].max(pair[j]);
            }
        }
        assert!(peaks.iter().all(|p| *p > 0.7));
        assert_eq!(Face::sample(3., 11, 1., 0.8, 0., false).jaw, 0.);
    }

    #[test]
    fn listening_brow_precedes_a_closed_mouth_smile_on_both_rigs() {
        for seed in [0, 64, 128] {
            for (walker, lift, nod) in [(true, 1.9, 4.), (false, 5.45, 6.65)] {
                let pose = |beat: f32| Face::sample(0., seed, 0., 1., 1.6 + beat, walker);
                let raised = pose(lift);
                let reply = pose(nod);
                assert!(raised.brow > reply.brow + 0.45);
                assert!(reply.smile > raised.smile + 0.35);
                assert_eq!(raised.jaw + reply.jaw, 0.);
                assert!(reply.lower_lid() > reply.upper_lid());
            }
        }
    }

    #[test]
    fn smiling_lids_do_not_overclose_or_change_the_blink_endpoint() {
        for i in 0..1000 {
            let face = Face::sample(i as f32 / 100., 0, 1., 1., 1., false);
            assert!((face.blink..=1.).contains(&face.lower_lid()));
            assert!((face.blink..=1.).contains(&face.upper_lid()));
        }
        let closed = Face::sample(0.95, 0, 1., 1., 1., false);
        assert_eq!((closed.lower_lid(), closed.upper_lid()), (1., 1.));
    }

    #[test]
    fn eyes_lead_the_head_then_settle_and_release() {
        for hz in [30., 60., 120.] {
            let mut gaze = Gaze::default();
            let target = Vec2::new(0.65, 1.);
            gaze.advance(target, 0.3, 1. / hz);
            assert!(gaze.eyes.x > gaze.head.x && gaze.eyes.y > gaze.head.y);
            for _ in 0..hz as usize {
                gaze.advance(target, 0.3, 1. / hz);
            }
            assert!(gaze.eyes.length() < 0.003);
            let face = Face::default();
            let left = face.eye(&gaze, 1.);
            let right = face.eye(&gaze, -1.);
            assert!(left.x < -0.02 && right.x > 0.02);
            assert_eq!(left.y, right.y);
            gaze.advance(Vec2::ZERO, 0., 1.);
            assert!(face.eye(&gaze, 1.).length() < 0.001);
        }
    }

    #[test]
    fn mouth_changes_shape_during_speech_and_relaxes_while_listening() {
        let host = |t| Face::sample(t, 12, 0., 1., t, false);
        let mut range = [0_f32; 2];
        for i in 0..150 {
            let face = host(i as f32 / 100.);
            range[0] = range[0].min(face.rounding);
            range[1] = range[1].max(face.rounding);
        }
        assert!(range[0] < -0.3 && range[1] > 0.3);
        let listener = host(7.);
        assert_eq!(listener.rounding, 0.);
        assert!(listener.brow_tilt.abs() > 0.02);
    }

    #[test]
    fn fixations_hold_then_return_to_centre() {
        let gaze = Gaze::default();
        let eye = |t, attention| Face::sample(t, 0, 0., attention, 0., false).eye(&gaze, 1.);
        // Still to within the drift that keeps a fixation alive.
        let still = |a: Vec2, b: Vec2| a.distance(b) < 0.032;
        assert!(still(eye(1., 0.), eye(1.7, 0.)));
        assert!(eye(1., 0.).x > eye(1., 1.).x);
        assert!(eye(2.6, 1.).y > 0.);
        assert!(still(eye(10.7, 0.), Vec2::ZERO));
    }

    #[test]
    fn a_resting_face_has_relaxed_lids_and_living_eyes() {
        for seed in [0, 7, 3456] {
            let (mut blinks, mut closed, mut moves) = (0, false, 0);
            let mut before = Vec2::ZERO;
            for i in 0..3600 {
                let face = Face::sample(i as f32 / 60., seed, 0., 0., 0., true);
                // Never wide open, never sleepy, and not a blank mouth.
                assert!((0.1..=1.).contains(&face.upper_lid()));
                assert!(face.blink > 0. || face.upper_lid() < 0.36);
                assert!(face.smile > 0.04 && face.smile < 0.25);
                blinks += usize::from(face.blink > 0.5 && !closed);
                closed = face.blink > 0.5;
                let eye = face.eye(&Gaze::default(), 1.);
                moves += usize::from(eye.distance(before) > 0.003);
                before = eye;
            }
            assert!((12..=20).contains(&blinks), "{blinks} blinks a minute");
            assert!((90..900).contains(&moves), "{moves} saccades a minute");
        }
    }
}
