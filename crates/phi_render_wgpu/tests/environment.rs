//! Tests that the 3D pass draws the sky glow and the fog of the environment of the frame.

mod common;

use common::Picture;
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PostProcessSettings,
};

const WIDTH: u32 = 160;
const HEIGHT: u32 = 100;

/// A black cube in front of the camera, with no light, in a black sky with the glow and the fog
/// of `environment`.
fn dark_world(environment: Environment) -> World {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 10.0),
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
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..environment
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        exposure: 1.0,
        saturation: 1.0,
        vibrance: 0.0,
        contrast: 1.0,
        ..Default::default()
    });
    let cube = world.spawn();
    world.insert_component(
        cube,
        Transform3D::from_xyz(0.0, 0.0, 0.0).with_uniform_scale(3.0),
    );
    world.insert_component(
        cube,
        Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::BLACK, 0.0, 1.0)),
    );
    world
}

fn render(world: &World) -> Picture {
    let mut renderer = HeadlessRenderer::new(WIDTH, HEIGHT).expect("headless renderer");
    let pixels = renderer
        .render_to_rgba8(&FrameDesc::extract(world), None)
        .expect("render the frame");
    Picture {
        width: WIDTH,
        pixels,
    }
}

#[test]
fn procedural_sky_tracks_rotation_but_not_translation() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        check_sky(level);
    }
}

fn check_sky(level: RenderLevel) {
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
    let mut sky = |settings, position: Vec3, direction: Vec3| {
        let mut world = dark_world(serde_json::from_str(settings).unwrap());
        world.insert_resource(Camera3D {
            position,
            target: position + direction,
            ..Default::default()
        });
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .expect("render sky")
    };
    // Keep the cube behind both views so only the background can change.
    let eye = Vec3::new(10.0, 0.0, 10.0);
    let gradient = sky("{}", eye, Vec3::Z);
    assert!(
        gradient == sky("{}", eye, Vec3::X),
        "{level:?} gradient turned"
    );
    let enabled = r#"{"procedural_sky":true}"#;
    let stars = sky(enabled, eye, Vec3::Z);
    assert!(stars != gradient, "opt-in still draws the default gradient");
    assert!(stars != sky(enabled, eye, Vec3::X), "sky did not turn");
    assert!(stars == sky(enabled, eye * 2.0, Vec3::Z), "sky moved");
}

#[test]
fn the_fog_gives_its_colour_to_a_far_surface() {
    let picture = render(&dark_world(Environment {
        fog_color: Color::rgb(0.0, 0.5, 0.0),
        fog_density: 5.0,
        ..Default::default()
    }));

    let [r, g, b] = picture.rgb(WIDTH / 2, HEIGHT / 2);
    assert!(
        g > 100 && r < 10 && b < 10,
        "expected green fog, got ({r},{g},{b})"
    );
}

#[test]
fn a_fog_density_of_0_gives_no_fog() {
    let picture = render(&dark_world(Environment {
        fog_color: Color::rgb(1.0, 1.0, 1.0),
        fog_density: 0.0,
        ..Default::default()
    }));

    assert_eq!(picture.rgb(WIDTH / 2, HEIGHT / 2), [0, 0, 0]);
}

#[test]
fn the_sky_adds_the_horizon_glow_of_the_environment() {
    let picture = render(&dark_world(Environment {
        sky_horizon_glow: Color::rgb(0.0, 0.5, 0.0),
        ..Default::default()
    }));

    // The glow band of the sky is at 52% of the height, and the cube is not at the left edge.
    let [r, g, b] = picture.rgb(2, HEIGHT * 52 / 100);
    assert!(
        g > 100 && r < 10 && b < 10,
        "expected a green glow, got ({r},{g},{b})"
    );
}
