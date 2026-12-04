//! Tests that the 3D pass draws a plane with its material only, with no lines of the engine.

mod common;

use common::Picture;
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, HeadlessRenderer};
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PostProcessSettings,
};

const WIDTH: u32 = 160;
const HEIGHT: u32 = 100;

#[test]
fn a_black_plane_with_no_light_is_black_in_each_pixel() {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 6.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        fog_color: Color::BLACK,
        fog_density: 0.0,
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let plane = world.spawn();
    world.insert_component(
        plane,
        Transform3D::from_xyz(0.0, 0.0, 0.0).with_uniform_scale(40.0),
    );
    world.insert_component(
        plane,
        Mesh3D::new(MeshShape3D::Plane, Material3D::pbr(Color::BLACK, 0.0, 1.0)),
    );

    let mut renderer = HeadlessRenderer::new(WIDTH, HEIGHT).expect("headless renderer");
    let picture = Picture {
        width: WIDTH,
        pixels: renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .expect("render the frame"),
    };

    let lit: Vec<(u32, u32, [u8; 3])> = (0..HEIGHT)
        .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
        .map(|(x, y)| (x, y, picture.rgb(x, y)))
        .filter(|(_, _, rgb)| *rgb != [0, 0, 0])
        .collect();
    assert!(
        lit.is_empty(),
        "{} pixels are not black, the first is {:?}",
        lit.len(),
        lit.first()
    );
}
