use bevy::{
    camera_controller::pan_camera::{PanCamera, PanCameraPlugin},
    light::{FogVolume, NotShadowCaster, NotShadowReceiver, VolumetricFog, VolumetricLight},
    prelude::*,
};

fn main() -> AppExit {
    App::new()
        .add_plugins((DefaultPlugins, PanCameraPlugin))
        .add_systems(Startup, setup_scene)
        .add_systems(Update, (enable_shadows, add_entities_imitating_skein))
        .run()
}

fn setup_scene(mut commands: Commands) {
    commands.insert_resource(GlobalAmbientLight::NONE);
    commands.insert_resource(ClearColor(Color::NONE));

    commands
        .spawn_scene(bsn! {
            Camera3d
            Transform::from_xyz(0., 0., 20.)
            VolumetricFog
        })
        .insert(PanCamera {
            pan_speed: 10.,
            ..default()
        });

    commands.spawn_scene(
        bsn! { WorldAssetRoot({GltfAssetLabel::Scene(0).from_asset("zone_master.gltf")}) },
    );
}

fn enable_shadows(
    mut commands: Commands,
    mut lights: Query<
        (
            Entity,
            AnyOf<(&mut DirectionalLight, &mut PointLight, &mut SpotLight)>,
        ),
        Or<(Added<DirectionalLight>, Added<PointLight>, Added<SpotLight>)>,
    >,
) {
    for (e, (dir, point, spot)) in &mut lights {
        commands.entity(e).insert(VolumetricLight);
        if let Some(mut dir) = dir {
            dir.shadow_maps_enabled = true;
        }

        if let Some(mut point) = point {
            point.shadow_maps_enabled = true;
        }

        if let Some(mut spot) = spot {
            spot.shadow_maps_enabled = true;
        }
    }
}

fn add_entities_imitating_skein(
    mut commands: Commands,
    entities: Query<(Entity, &Name), Added<Name>>,
) {
    for (e, name) in &entities {
        match &**name {
            "fog" => {
                commands.entity(e).insert(FogVolume {
                    absorption: 0.,
                    density_factor: 0.1,
                    scattering: 0.64,
                    scattering_asymmetry: 0.75,
                    ..default()
                });
            }
            "headlight_bulb" => {
                commands.entity(e).insert((
                    NotShadowCaster,
                    NotShadowReceiver,
                    PointLight {
                        shadow_maps_enabled: true,
                        intensity: 750000.,
                        radius: 0.6,
                        ..default()
                    },
                    VolumetricLight,
                ));
            }
            _ => {}
        }
    }
}
