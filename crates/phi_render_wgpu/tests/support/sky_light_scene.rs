use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{AmbientOcclusion, FrameDesc};
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PostProcessSettings,
};

pub fn frame() -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 1.5, 12.0),
        target: Vec3::ZERO,
        fov_y_degrees: 36.0,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::rgb(0.08, 0.7, 1.1),
        sky_horizon: Color::rgb(1.1, 0.4, 0.08),
        sky_horizon_glow: Color::rgb(1.3, 0.9, 0.3),
        sky_ambient: Color::rgb(0.10, 0.11, 0.13),
        ground_ambient: Color::rgb(0.03, 0.03, 0.04),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    for (index, roughness) in [1.0, 0.75, 0.5, 0.25, 0.05].into_iter().enumerate() {
        let entity = world.spawn();
        world.insert_component(
            entity,
            Transform3D::from_xyz((index as f32 - 2.0) * 2.2, 0.0, 0.0).with_uniform_scale(1.8),
        );
        world.insert_component(
            entity,
            Mesh3D::new(
                MeshShape3D::Sphere,
                Material3D::pbr(Color::rgb(0.85, 0.85, 0.85), 1.0, roughness),
            ),
        );
    }
    let mut frame = FrameDesc::extract(&world);
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    frame
}
