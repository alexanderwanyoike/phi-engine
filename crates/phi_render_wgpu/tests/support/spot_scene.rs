use std::f32::consts::FRAC_PI_2;

use phi_core::{Color, Quat, Transform3D, Vec3, World};
use phi_render::FrameDesc;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PostProcessSettings,
    SpotLight,
};

pub fn frame(range: f32) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 8.0, 0.0),
        target: Vec3::ZERO,
        up: Vec3::Z,
        fov_y_degrees: 60.0,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        exposure: 1.0,
        saturation: 1.0,
        vibrance: 0.0,
        contrast: 1.0,
        ..Default::default()
    });
    let plane = world.spawn();
    world.insert_component(
        plane,
        Transform3D::default().with_scale(Vec3::new(12.0, 1.0, 12.0)),
    );
    world.insert_component(
        plane,
        Mesh3D::new(
            MeshShape3D::Plane,
            Material3D {
                albedo: Color::WHITE,
                roughness: 1.0,
                metallic: 0.0,
                ..Default::default()
            },
        ),
    );
    let spot = world.spawn();
    world.insert_component(
        spot,
        Transform3D::from_xyz(0.0, 3.0, 0.0).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
    );
    world.insert_component(
        spot,
        SpotLight {
            color: Color::WHITE,
            range,
            intensity: 12.0,
            inner_angle: 0.2,
            outer_angle: 0.6,
            shadows: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
            shadow_caster_layers: phi_scene::LayerMask::ALL,
        },
    );
    FrameDesc::extract(&world)
}
