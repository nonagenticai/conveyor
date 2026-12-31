//! A reversible lighting change independent of the building clock and tenant state.
use crate::{
    app::quality::RenderProfile,
    building::{materials::Art, scene::ROOM_HEIGHT},
    model::{
        layout::{GLASS_Z, SLAB_W},
        sky::{
            SkyFade,
            weather::{daylight, inscatter},
        },
    },
};
use bevy::{light::EnvironmentMapLight, pbr::DistanceFog, prelude::*};

#[derive(Resource, Default)]
pub(crate) struct Lighting {
    pub night: SkyFade,
    pub rain: SkyFade,
    /// The blends last written to the scene; nothing is written until then.
    applied: Option<(f32, f32)>,
}

/// Original intensity survives reversals and newly furnished floors.
#[derive(Component)]
pub(crate) struct CeilingLamp(pub f32);

#[derive(Component)]
pub(super) struct WindowFill(u32);

#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    mut commands: Commands,
    profile: Res<RenderProfile>,
    active: Res<super::ActiveFloor>,
    new_floors: Query<(Entity, &super::FloorRoot), Added<super::FloorRoot>>,
    mut windows: Query<(&WindowFill, &mut SpotLight, &mut Visibility)>,
    time: Res<Time>,
    mut lighting: ResMut<Lighting>,
    mut sun: Query<&mut DirectionalLight>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sky: Query<&mut EnvironmentMapLight>,
    mut fog: Query<&mut DistanceFog>,
    mut lamps: Query<(&CeilingLamp, &mut PointLight)>,
    art: Res<Art>,
    city: Option<Res<super::environment::City>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    lighting.night.advance(time.delta_secs());
    lighting.rain.advance(time.delta_secs());
    let wet = lighting.rain.blend();
    let t = lighting.night.blend();
    let daylight = daylight(t, wet);
    // Five overlapping cones outside the glass approximate a continuous
    // luminous wall. The broad sources catch faces, metal and the stone
    // promenade without adding a shadow map or lighting the rear desks.
    if *profile == RenderProfile::Full {
        let [r, g, b] = daylight.window;
        let intensity = r.max(g).max(b);
        let color = Color::linear_rgb(r / intensity, g / intensity, b / intensity);
        let visible = |level| {
            if active.level == level {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            }
        };
        for (root, floor) in &new_floors {
            commands.entity(root).with_children(|parent| {
                for bay in -2..=2 {
                    parent.spawn((
                        WindowFill(floor.level),
                        SpotLight {
                            color,
                            intensity,
                            radius: 1.55,
                            range: 8.,
                            inner_angle: 0.55,
                            outer_angle: 1.06,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        // A spotlight faces local -Z, into the room.
                        Transform::from_xyz(
                            bay as f32 * SLAB_W / 5.,
                            ROOM_HEIGHT * 0.5,
                            GLASS_Z + 2.5,
                        ),
                        visible(floor.level),
                    ));
                }
            });
        }
        for (fill, mut light, mut visibility) in &mut windows {
            visibility.set_if_neq(visible(fill.0));
            if light.intensity != intensity || light.color != color {
                light.intensity = intensity;
                light.color = color;
            }
        }
    }
    // The HDR sky can arrive after the player changes lighting.
    for mut map in &mut sky {
        let intensity = super::environment::INTENSITY * daylight.reflections;
        if map.intensity != intensity {
            map.intensity = intensity;
        }
    }
    for (lamp, mut light) in &mut lamps {
        let intensity = lamp.0 * (1. + 1.15 * t + 0.12 * wet);
        if light.intensity != intensity {
            light.intensity = intensity;
        }
    }
    if lighting.applied == Some((t, wet)) {
        return;
    }
    lighting.applied = Some((t, wet));
    let blend = |a: Color, b: Color| a.to_linear().mix(&b.to_linear(), t);
    for mut light in &mut sun {
        light.illuminance = daylight.sun_lux;
        light.color = blend(Color::srgb(1., 0.83, 0.63), Color::srgb(0.35, 0.54, 1.))
            .mix(
                &blend(Color::srgb(0.78, 0.88, 1.), Color::srgb(0.26, 0.45, 0.88)),
                wet,
            )
            .into();
    }
    // After dark the ceiling and pale walls carry the fixtures' light round
    // the room. Keep it cooler than the lamps but not saturated blue, so
    // faces, cloth and stone all hold their colour and form.
    ambient.color = blend(Color::srgb(0.62, 0.77, 0.94), Color::srgb(0.70, 0.76, 0.98)).into();
    ambient.brightness = 168. + 300. * t;
    for mut haze in &mut fog {
        haze.color = blend(Color::srgb(0.91, 0.62, 0.47), Color::srgb(0.07, 0.11, 0.27))
            .mix(
                &blend(Color::srgb(0.55, 0.62, 0.72), Color::srgb(0.09, 0.14, 0.24)),
                wet,
            )
            .into();
        haze.falloff = bevy::pbr::FogFalloff::Linear {
            start: 60. - 46. * wet,
            end: 900. - 760. * wet,
        };
        // Choose what the haze adds around the sun, not what multiplies it.
        let scattered = blend(
            Color::linear_rgb(0.55, 0.26, 0.09),
            Color::linear_rgb(0.01, 0.02, 0.05),
        )
        .mix(
            &blend(
                Color::linear_rgb(0.10, 0.11, 0.12),
                Color::linear_rgb(0.008, 0.014, 0.03),
            ),
            wet,
        );
        let [r, g, b] = inscatter(
            [scattered.red, scattered.green, scattered.blue],
            daylight.sun_lux,
        );
        haze.directional_light_color = Color::linear_rgb(r, g, b);
    }
    // The sky plate, the district and its lamps.
    let mut sky = blend(Color::WHITE, Color::srgb(0.24, 0.35, 0.66));
    sky.red *= 1. - 0.74 * wet;
    sky.green *= 1. - 0.5 * wet;
    sky.blue *= 1. - 0.22 * wet;
    let paint = |materials: &mut Assets<StandardMaterial>, handle, color: LinearRgba| {
        if let Some(mut material) = materials.get_mut(handle) {
            material.base_color = color.into();
        }
    };
    paint(&mut materials, &art.city, sky);
    if let Some(city) = city {
        // Rain takes the warmth out of the walls before it darkens them.
        let walls = blend(Color::WHITE, Color::linear_rgb(0.13, 0.17, 0.30)).mix(
            &blend(
                Color::linear_rgb(0.56, 0.68, 0.84),
                Color::linear_rgb(0.10, 0.13, 0.22),
            ),
            wet,
        );
        paint(&mut materials, &city.daylight, walls);
        let shine = (0.26 + 0.9 * t + 0.2 * wet).min(1.2);
        paint(
            &mut materials,
            &city.glow,
            LinearRgba::rgb(shine, shine, shine),
        );
    }
}

#[derive(Component)]
pub(crate) struct TaskLamp(pub u32);

/// Fade the pool out beyond the work area. Never light cached neighbouring floors.
pub(super) fn tasks(
    active: Res<super::ActiveFloor>,
    lighting: Res<Lighting>,
    player: Query<&Transform, With<super::Avatar>>,
    mut lamps: Query<(&TaskLamp, &Transform, &mut SpotLight, &mut Visibility)>,
) {
    let Ok(player) = player.single() else { return };
    let lumens = 380. + 340. * lighting.night.blend() + 120. * lighting.rain.blend();
    for (lamp, pose, mut light, mut visibility) in &mut lamps {
        let distance = player.translation.xz().distance(pose.translation.xz());
        if active.level != lamp.0 || distance >= 7. {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let fade = ((7. - distance) / 3.).min(1.);
        let intensity = lumens * fade * fade * (3. - 2. * fade);
        if light.intensity != intensity {
            light.intensity = intensity;
        }
    }
}
