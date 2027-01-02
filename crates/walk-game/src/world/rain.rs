//! Wind-driven rain behind the glass, beads and runoff on its outer face.
use crate::{
    building::materials::image,
    model::{
        art,
        layout::GLASS_Z,
        sky::weather::{RUNOFF_SIZE, RainLayer, runoff},
    },
};
use bevy::{light::NotShadowCaster, math::Affine2, prelude::*};

#[derive(Component)]
pub(super) struct Rain {
    motion: RainLayer,
    opacity: f32,
}

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let streaks = images.add(image(512, 512, art::rainfall(false), true, true));
    let beads = images.add(image(512, 512, art::rainfall(true), true, true));
    let trails = images.add(image(RUNOFF_SIZE, RUNOFF_SIZE, runoff(), true, true));
    let panel = meshes.add(Rectangle::new(72., 48.));
    for (texture, depth, motion, opacity, tile) in [
        (beads, 0.032, RainLayer::Beads, 0.53, 2.1),
        (trails, 0.024, RainLayer::Runoff, 0.64, 1.85),
        (
            streaks.clone(),
            1.7,
            RainLayer::Air { speed: 1.58 },
            0.54,
            4.,
        ),
        (streaks, 5.6, RainLayer::Air { speed: 1.16 }, 0.44, 5.),
    ] {
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(texture),
            unlit: true,
            fog_enabled: false,
            alpha_mode: AlphaMode::Blend,
            uv_transform: Affine2::from_scale(Vec2::new(72., 48.) / tile),
            ..default()
        });
        commands.spawn((
            Mesh3d(panel.clone()),
            MeshMaterial3d(material),
            Transform::from_xyz(0., 18., GLASS_Z + depth)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            Visibility::Hidden,
            Pickable::IGNORE,
            NotShadowCaster,
            Rain { motion, opacity },
        ));
    }
}

pub(super) fn animate(
    time: Res<Time>,
    lighting: Res<super::lighting::Lighting>,
    mut layers: Query<(&Rain, &MeshMaterial3d<StandardMaterial>, &mut Visibility)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let wet = lighting.rain.blend();
    for (rain, handle, mut visibility) in &mut layers {
        if wet == 0. {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        if let Some(mut layer) = materials.get_mut(&handle.0) {
            let [r, g, b, coverage] = rain.motion.tint(lighting.night.blend(), wet);
            layer.base_color = Color::srgba(r, g, b, coverage * rain.opacity);
            layer.uv_transform.translation =
                Vec2::from_array(rain.motion.offset(time.elapsed_secs()));
        }
    }
}
