//! A reversible lighting change independent of the building clock and tenant state.
use crate::{
    app::quality::RenderProfile,
    building::{materials::Art, scene::ROOM_HEIGHT},
    model::{
        layout::{GLASS_Z, SLAB_W},
        sky::{SkyFade, weather::daylight},
    },
};
use bevy::{light::EnvironmentMapLight, pbr::DistanceFog, prelude::*};

#[derive(Resource, Default)]
pub(crate) struct Lighting {
    pub night: SkyFade,
    pub rain: SkyFade,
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
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let before = lighting.night.blend();
    let was_wet = lighting.rain.blend();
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
        let intensity = lamp.0 * (1. + 0.34 * t + 0.12 * wet);
        if light.intensity != intensity {
            light.intensity = intensity;
        }
    }
    if before == t && was_wet == wet {
        return;
    }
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
    ambient.color = blend(Color::srgb(0.62, 0.77, 0.94), Color::srgb(0.37, 0.53, 1.)).into();
    for mut haze in &mut fog {
        haze.color = blend(Color::srgb(0.91, 0.62, 0.47), Color::srgb(0.07, 0.11, 0.27))
            .mix(
                &blend(Color::srgb(0.55, 0.62, 0.72), Color::srgb(0.09, 0.14, 0.24)),
                wet,
            )
            .into();
        haze.falloff = bevy::pbr::FogFalloff::Linear {
            start: 40. - 26. * wet,
            end: 400. - 270. * wet,
        };
        haze.directional_light_color =
            blend(Color::srgb(1., 0.75, 0.5), Color::srgb(0.16, 0.26, 0.6))
                .mix(
                    &blend(Color::srgb(0.46, 0.55, 0.67), Color::srgb(0.08, 0.16, 0.36)),
                    wet,
                )
                .into();
    }
    for (handle, dusk, night) in [
        (&art.city, Color::WHITE, Color::srgb(0.19, 0.3, 0.64)),
        (&art.facade, Color::WHITE, Color::srgb(0.28, 0.41, 0.66)),
        (&art.windows, Color::BLACK, Color::linear_rgb(2.4, 2.1, 1.8)),
    ] {
        if let Some(mut material) = materials.get_mut(handle) {
            let mut color = blend(dusk, night);
            if handle == &art.city {
                color.red *= 1. - 0.74 * wet;
                color.green *= 1. - 0.5 * wet;
                color.blue *= 1. - 0.22 * wet;
            }
            material.base_color = color.into();
        }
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
