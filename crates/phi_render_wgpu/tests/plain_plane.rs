//! Tests that the 3D pass draws a plane with its material only, with no lines of the engine.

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

#[test]
fn a_matte_floor_keeps_its_tone_at_grazing_angles() {
    let mut world = World::new();
    world.insert_resource(DirectionalLight {
        direction: Vec3::new(0.54, -0.84, -0.32),
        intensity: 2.5,
        ..Default::default()
    });
    world.insert_resource(Environment {
        fog_density: 0.0,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let floor = world.spawn();
    world.insert_component(
        floor,
        Transform3D::from_xyz(0.0, 0.0, 0.0).with_uniform_scale(80.0),
    );
    world.insert_component(
        floor,
        Mesh3D::new(
            MeshShape3D::Plane,
            Material3D::pbr(Color::rgb(0.24, 0.15, 0.09), 0.0, 1.0),
        ),
    );
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let samples = [4.0, 1.3, 0.7].map(|height| {
            world.insert_resource(Camera3D {
                position: Vec3::new(0.0, height, 10.0),
                target: Vec3::ZERO,
                ..Default::default()
            });
            let mut frame = FrameDesc::extract(&world);
            frame.graphics.cel_lighting = true;
            let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
            pixels[((HEIGHT / 2 * WIDTH + WIDTH / 2) * 4) as usize]
        });
        assert!(samples[0] > 50);
        assert!(
            samples.iter().all(|v| v.abs_diff(samples[0]) < 6),
            "{level:?}: {samples:?}"
        );
        let mut frame = FrameDesc::extract(&world);
        frame.graphics.cel_lighting = true;
        frame.sun.intensity = 0.0;
        frame.environment.sky_ambient = Color::BLACK;
        frame.environment.ground_ambient = Color::BLACK;
        frame.environment.sky_zenith = Color::WHITE;
        frame.environment.sky_horizon = Color::WHITE;
        frame.environment.sky_light_intensity = 1.0;
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(pixels[((HEIGHT / 2 * WIDTH + WIDTH / 2) * 4) as usize] > 50);
    }
}

#[test]
fn a_black_plane_with_no_light_is_black_in_each_pixel_in_a_red_sky() {
    assert_plane_and_sky(None);
}

#[test]
fn a_headless_capture_draws_the_plane_and_sky_on_standard() {
    assert_plane_and_sky(Some(RenderLevel::Standard));
}

fn assert_plane_and_sky(requested: Option<RenderLevel>) {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 2.0, 8.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::rgb(1.0, 0.0, 0.0),
        sky_horizon: Color::rgb(1.0, 0.0, 0.0),
        sky_horizon_glow: Color::BLACK,
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        fog_color: Color::BLACK,
        fog_density: 0.0,
        ..Default::default()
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

    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, requested).expect("headless renderer");
    if let Some(level) = requested {
        assert_eq!(renderer.caps().level, level, "capture renderer level");
    }
    let picture = Picture {
        width: WIDTH,
        pixels: renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .expect("render the frame"),
    };

    // The sky is red, so a pixel that is not black or red has colour from the engine.
    let other: Vec<(u32, u32, [u8; 3])> = (0..HEIGHT)
        .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
        .map(|(x, y)| (x, y, picture.rgb(x, y)))
        .filter(|(_, _, [_, g, b])| *g != 0 || *b != 0)
        .collect();
    assert!(
        other.is_empty(),
        "{} pixels are not black or red, the first is {:?}",
        other.len(),
        other.first()
    );
    // The camera looks a little down, so the plane is at the middle and the bottom, and the sky
    // is at the top.
    assert_eq!(picture.rgb(WIDTH / 2, HEIGHT - 1), [0, 0, 0]);
    assert_eq!(picture.rgb(WIDTH / 2, HEIGHT / 2), [0, 0, 0]);
    assert!(
        picture.rgb(WIDTH / 2, 0)[0] > 100,
        "expected the red sky at the top"
    );
}
