//! Basic renders meshes and depth from the same frame description as the GPU.

use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::FrameDesc;
use phi_render_cpu::CpuRenderer;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PointLight,
    PostProcessSettings,
};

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
    let mut frame = FrameDesc::extract(&world);
    for order in ["extracted", "reversed"] {
        let png = renderer
            .render_to_png_bytes(&frame, None)
            .expect("Basic 3D screenshot");
        let picture = image::load_from_memory(&png)
            .expect("PNG pixels")
            .to_rgba8();
        let centre = picture.get_pixel(160, 90);
        assert!(
            centre[0] > 180 && centre[1] < 100,
            "the near red cube must hide the far green cube in {order} order: {centre:?}"
        );
        assert!(
            picture.get_pixel(10, 10)[0] < 20,
            "the sky stays dark outside the meshes"
        );
        frame.meshes.reverse();
    }
}

#[test]
fn a_point_light_illuminates_the_middle_of_a_large_basic_plane() {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 6.0, 0.0),
        target: Vec3::ZERO,
        up: Vec3::NEG_Z,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });

    let floor = world.spawn();
    world.insert_component(
        floor,
        Transform3D::from_xyz(0.0, 0.0, 0.0).with_uniform_scale(20.0),
    );
    world.insert_component(
        floor,
        Mesh3D::new(MeshShape3D::Plane, Material3D::default()),
    );
    let lamp = world.spawn();
    world.insert_component(lamp, Transform3D::from_xyz(0.0, 0.75, 0.0));
    world.insert_component(lamp, PointLight::new(Color::WHITE, 15.0, 2.0));

    let mut renderer = CpuRenderer::new(320, 180).expect("CPU renderer");
    renderer
        .render(&FrameDesc::extract(&world), None)
        .expect("Basic 3D picture");
    let brightness = |x: usize, y: usize| renderer.rgba()[(y * 320 + x) * 4];
    assert!(brightness(160, 90) > 220, "the lamp lights the centre");
    assert!(
        brightness(24, 90) < 20,
        "the floor beyond its range stays dark"
    );
}

#[path = "../../phi_scene/tests/gltf_fixture/posed_strip.rs"]
mod posed_strip;

#[test]
fn basic_draws_the_strip_bent_by_its_bones() {
    let mut renderer = CpuRenderer::new(240, 180).expect("CPU renderer");
    renderer
        .render(&FrameDesc::extract(&posed_strip::strip_world(true)), None)
        .unwrap();
    let reference = renderer.rgba().to_vec();
    renderer
        .render(&FrameDesc::extract(&posed_strip::strip_world(false)), None)
        .unwrap();
    let picture = renderer.rgba();
    let illuminated = reference
        .chunks_exact(4)
        .filter(|pixel| pixel[1] > 160)
        .count();
    assert!(illuminated > 1000);
    let differing_pixels = picture
        .chunks_exact(4)
        .zip(reference.chunks_exact(4))
        .filter(|(actual, expected)| {
            actual
                .iter()
                .zip(expected.iter())
                .any(|(&actual, &expected)| actual.abs_diff(expected) > 3)
        })
        .count();
    assert!(
        differing_pixels <= 8,
        "{differing_pixels} pixels differ from the hand-positioned reference"
    );
}

#[test]
fn a_reflected_joint_does_not_reverse_the_faces_of_other_joints() {
    let mut frame = FrameDesc::extract(&posed_strip::strip_world(false));
    frame.meshes[0].material.double_sided = false;
    let mut renderer = CpuRenderer::new(240, 180).unwrap();
    renderer.render(&frame, None).unwrap();
    // The far tip is only influenced by joint 1.
    let pixel = (90 * 240 + 78) * 4;
    let expected = renderer.rgba()[pixel..pixel + 4].to_vec();
    assert!(expected[1] > 160);
    frame.joint_matrices[0] = phi_core::Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    renderer.render(&frame, None).unwrap();
    assert_eq!(&renderer.rgba()[pixel..pixel + 4], expected);
}
