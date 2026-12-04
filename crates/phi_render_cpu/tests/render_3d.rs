//! Basic renders meshes and depth from the same frame description as the GPU.

use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::FrameDesc;
use phi_render_cpu::CpuRenderer;
use phi_scene::{Camera3D, Environment, Material3D, Mesh3D, MeshShape3D, PostProcessSettings};

#[test]
fn a_nearer_emissive_cube_hides_a_farther_cube_in_the_basic_picture() {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 5.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });

    let near = world.spawn();
    world.insert_component(
        near,
        Transform3D::from_xyz(0.0, 0.0, 1.0).with_uniform_scale(1.5),
    );
    world.insert_component(
        near,
        Mesh3D::new(
            MeshShape3D::Cube,
            Material3D::emissive(Color::rgb(1.0, 0.0, 0.0), 2.0),
        ),
    );
    let far = world.spawn();
    world.insert_component(
        far,
        Transform3D::from_xyz(0.0, 0.0, -1.0).with_uniform_scale(2.0),
    );
    world.insert_component(
        far,
        Mesh3D::new(
            MeshShape3D::Cube,
            Material3D::emissive(Color::rgb(0.0, 1.0, 0.0), 2.0),
        ),
    );

    let mut renderer = CpuRenderer::new(320, 180).expect("CPU renderer");
    let png = renderer
        .render_to_png_bytes(&FrameDesc::extract(&world), None)
        .expect("Basic 3D screenshot");
    let picture = image::load_from_memory(&png)
        .expect("PNG pixels")
        .to_rgba8();
    let centre = picture.get_pixel(160, 90);
    assert!(
        centre[0] > 180 && centre[1] < 100,
        "the near red cube must hide the far green cube: {centre:?}"
    );
    assert!(
        picture.get_pixel(10, 10)[0] < 20,
        "the sky stays dark outside the meshes"
    );
}
