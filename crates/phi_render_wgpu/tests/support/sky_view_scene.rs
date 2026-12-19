//! A texture view with the gradient sky that looks to the side, shown on a screen in the main
//! view.

use std::f32::consts::FRAC_PI_2;

use phi_core::{Color, Quat, Transform3D, Vec3, World};
use phi_render::{AmbientOcclusion, FrameDesc};
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PostProcessSettings,
    RenderTextureSize, RenderTextures, TextureCamera3D, TextureLink,
};

/// The texture camera is above the screen and looks to +X, where only it sees a green cube.
pub fn frame() -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.4, 5.0),
        target: Vec3::ZERO,
        fov_y_degrees: 50.0,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        direction: Vec3::new(-0.3, -1.0, -0.4),
        intensity: 1.0,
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
    let textures =
        RenderTextures::new([("side".to_owned(), RenderTextureSize::Pixels(128, 72))].into())
            .unwrap();
    let target = textures.get("side").unwrap().0;
    world.insert_resource(textures);
    let camera = world.spawn();
    world.insert_component(
        camera,
        Transform3D {
            position: Vec3::new(0.0, 3.0, 0.0),
            rotation: Quat::from_rotation_y(-FRAC_PI_2),
            ..Default::default()
        },
    );
    world.insert_component(camera, TextureCamera3D::new(target));
    let cube = world.spawn();
    world.insert_component(
        cube,
        Transform3D::from_xyz(6.0, 3.0, 0.0).with_uniform_scale(1.5),
    );
    world.insert_component(
        cube,
        Mesh3D::new(
            MeshShape3D::Cube,
            Material3D::pbr(Color::rgb(0.1, 0.8, 0.2), 0.0, 0.6),
        ),
    );
    let screen = world.spawn();
    world.insert_component(
        screen,
        Transform3D::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(3.2, 1.8, 0.05)),
    );
    let mut material = Material3D::pbr(Color::BLACK, 0.0, 0.8);
    material.emissive = Color::WHITE;
    material.emissive_strength = 1.0;
    material.emissive_texture = Some(TextureLink::Render(target));
    world.insert_component(screen, Mesh3D::new(MeshShape3D::Cube, material));
    let mut frame = FrameDesc::extract(&world);
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    frame
}
