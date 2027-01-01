//! Floor guidance projected onto the active slab. The textures are built once
//! and reused on every floor, including when a new trip replaces a previous one.
mod badge;

use crate::building::materials::image;
use crate::model::{
    mission::Mission, navigation::ClickWalk, seating::PlayerSeat, traversal::floor_base,
};
use crate::shell::hud::mission::shows;
use bevy::{light::NotShadowCaster, prelude::*};

use super::{ActiveFloor, Avatar};
use crate::model::navigation::sign::{self, Symbol};
use wasm_bindgen::prelude::wasm_bindgen;

// A cached MediaQueryList follows OS preference changes during play.
#[wasm_bindgen]
extern "C" {
    type MotionPreference;
    #[wasm_bindgen(js_namespace = window, js_name = matchMedia, catch)]
    fn preference(query: &str) -> Result<MotionPreference, wasm_bindgen::JsValue>;
    #[wasm_bindgen(method, getter)]
    fn matches(this: &MotionPreference) -> bool;
}

thread_local! {
    static REDUCE: Option<MotionPreference> = preference("(prefers-reduced-motion: reduce)").ok();
}

#[derive(Component)]
pub(super) enum Guide {
    Step(usize),
    Bend,
    Goal,
    Badge(Symbol),
}

const STEPS: usize = 14;

fn decal(images: &mut Assets<Image>, goal: bool, ink: [u8; 4]) -> StandardMaterial {
    // Measured in local plane space. A dark keyline keeps the luminous
    // chevrons legible on sunlit stone as well as dark carpet.
    let mut pixels = Vec::with_capacity(64 * 64 * 4);
    for row in 0..64 {
        for col in 0..64 {
            let p = (Vec2::new(col as f32, row as f32) - Vec2::splat(31.5)) / 32.;
            let (distance, color) = if goal {
                let r = p.length();
                let ring = (r - 0.76).abs() - 0.053;
                let diamond = p.x.abs() + p.y.abs() - 0.29;
                (ring.min(diamond), ink)
            } else {
                // Both arms point toward -Z, the route marker's local forward.
                let arm = Vec2::new(0.65, 0.58);
                let q = Vec2::new(p.x.abs(), p.y + 0.29);
                let along = (q.dot(arm) / arm.length_squared()).clamp(0., 1.);
                (q.distance(arm * along) - 0.127, ink)
            };
            let rgba = if distance <= 0. {
                color
            } else {
                let alpha = (1. - distance / 0.135).clamp(0., 1.);
                [9, 15, 30, (230. * alpha.sqrt()) as u8]
            };
            pixels.extend_from_slice(&rgba);
        }
    }
    StandardMaterial {
        base_color_texture: Some(images.add(image(64, 64, pixels, true, false))),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    }
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let patch = meshes.add(Plane3d::default().mesh().size(1., 1.));
    let arrow = materials.add(decal(&mut images, false, [97, 255, 227, 255]));
    let bend = materials.add(decal(&mut images, false, [255, 201, 88, 255]));
    let goal = materials.add(decal(&mut images, true, [255, 91, 165, 255]));
    let panel = meshes.add(Rectangle::new(1., 1.));
    for (guide, material) in (0..STEPS)
        .map(|i| (Guide::Step(i), arrow.clone()))
        .chain([(Guide::Goal, goal), (Guide::Bend, bend)])
        .chain(badge::SYMBOLS.map(|symbol| {
            (
                Guide::Badge(symbol),
                materials.add(badge::material(&mut images, symbol)),
            )
        }))
    {
        let mesh = if matches!(guide, Guide::Badge(_)) {
            &panel
        } else {
            &patch
        };
        commands.spawn((
            guide,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            Pickable::IGNORE,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn place(
    active: Res<ActiveFloor>,
    walk: Res<ClickWalk>,
    mission: Res<Mission>,
    seat: Res<PlayerSeat>,
    prompt: Res<super::WorldPrompt>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    time: Res<Time>,
    clean: Res<super::CleanView>,
    player: Query<&Transform, With<Avatar>>,
    camera: Query<&Transform, With<Camera3d>>,
    mut guides: Query<
        (&Guide, &mut Transform, &mut Visibility),
        (Without<Avatar>, Without<Camera3d>),
    >,
) {
    // The player's own route wins. Otherwise show the way to the objective,
    // which never steers the walker.
    let (walk, to_lift) = match mission.trail() {
        Some(guide)
            if walk.target(active.level).is_none()
                && !walk.guiding()
                && shows(&seat, &prompt, &windows, &scale) =>
        {
            guide
        }
        _ => (&*walk, walk.guiding()),
    };
    let target = walk.target(active.level).filter(|_| !clean.active);
    let (Ok(player), Some(goal)) = (player.single(), target) else {
        for (_, _, mut visible) in &mut guides {
            visible.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let origin = player.translation.xz();
    let path = walk.trail(active.level, origin);
    // Point along the exit aisle. Keep the corner and destination readable
    // by suppressing ordinary arrows under each marker.
    let route = walk.directions(active.level, origin);
    let marker = route.and_then(|route| sign::next(route, goal, to_lift));
    let bend = route
        .and_then(|cue| cue.bend)
        .filter(|b| (0.50..=10.).contains(&b.distance) && b.point.distance(goal) > 0.85);
    let height = floor_base(active.level) + 0.042;
    let phase = REDUCE.with(|query| {
        query
            .as_ref()
            .filter(|q| !q.matches())
            .map(|_| time.elapsed_secs() * 4.)
    });
    for (guide, mut pose, mut visible) in &mut guides {
        match *guide {
            Guide::Step(index) => {
                let Some(&(p, dir)) = path.get(index).filter(|(p, _)| {
                    p.distance(goal) > 0.58 && bend.is_none_or(|b| b.point.distance(*p) > 0.57)
                }) else {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                };
                pose.translation = Vec3::new(p.x, height, p.y);
                pose.rotation = Quat::from_rotation_y((-dir.x).atan2(-dir.y));
                // Index from the destination to keep the travelling pulse continuous
                // as the closest step disappears underneath the player.
                let wave = phase.map_or(0.75, |t| {
                    0.5 + 0.5 * (t + (path.len() - index) as f32 * 1.15).sin()
                });
                pose.scale = Vec3::splat(0.44 + 0.13 * wave.powi(3));
            }
            Guide::Bend => {
                let Some(b) = bend else {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                };
                pose.translation = Vec3::new(b.point.x, height + 0.001, b.point.y);
                pose.rotation = Quat::from_rotation_y((-b.exit.x).atan2(-b.exit.y));
                pose.scale = Vec3::splat(0.82);
            }
            Guide::Goal => {
                pose.translation = Vec3::new(goal.x, height + 0.002, goal.y);
                pose.scale =
                    Vec3::splat(sign::ring_size(route.map_or(2.5, |r| r.remaining), phase));
            }
            Guide::Badge(symbol) => {
                let (Some(sign), Ok(eye)) =
                    (marker.filter(|m| m.symbol == symbol), camera.single())
                else {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                };
                // Project one small badge above the aisle, with normal depth
                // testing. Keep it clear of the player's head and its label.
                let anchor = Vec3::new(sign.point.x, height + 2.56, sign.point.y);
                let offset = anchor - eye.translation;
                let depth = offset.dot(*eye.forward());
                // A left/right cue is relative to the walker's approach. When
                // looking back, only the world-aligned floor decals make sense.
                if depth < 1.4
                    || (matches!(symbol, Symbol::Turn(_))
                        && eye
                            .forward()
                            .xz()
                            .dot((sign.point - origin).normalize_or_zero())
                            < 0.45)
                {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                }
                pose.translation = anchor;
                pose.rotation = eye.rotation;
                pose.scale = Vec3::splat((depth * 0.068).min(0.64));
            }
        }
        visible.set_if_neq(Visibility::Inherited);
    }
}
