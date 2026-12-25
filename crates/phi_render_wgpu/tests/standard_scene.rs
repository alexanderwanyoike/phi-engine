//! Render the Standard scene both directly and with bloom.

use phi_core::{Color, Transform2D, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera2D, PostProcessSettings, Shape2D, Sprite2D};

#[test]
fn standard_draws_a_sprite_and_restores_the_picture_when_bloom_is_disabled() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    const CYAN: Color = Color::rgb(0.08, 0.92, 1.0);
    let sprite = world.spawn();
    world.insert_component(sprite, Transform2D::from_xy(0.0, 0.0).with_scale(2.5, 2.5));
    world.insert_component(
        sprite,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(CYAN, 3.2, Shape2D::Circle)
        },
    );
    let mut frame = FrameDesc::extract(&world);

    let mut renderer = HeadlessRenderer::new_with_level(160, 100, Some(RenderLevel::Standard))
        .expect("Standard renderer");
    assert_eq!(renderer.caps().level, RenderLevel::Standard);

    let unlit = renderer
        .render_to_rgba8(&frame, None)
        .expect("direct output");
    let center = ((50 * 160) + 80) * 4;
    assert!(
        unlit[center + 1] > 180 && unlit[center + 2] > 180,
        "the direct output must show the cyan sprite"
    );
    assert_eq!(
        &unlit[..4],
        &[0, 0, 0, 255],
        "the clear background is opaque black"
    );

    frame.post.bloom_enabled = true;
    let lit = renderer
        .render_to_rgba8(&frame, None)
        .expect("bloom output");
    assert!(
        lit.as_chunks::<4>()
            .0
            .iter()
            .zip(unlit.as_chunks::<4>().0.iter())
            .any(|(with_bloom, without)| {
                without[..3] == [0, 0, 0] && with_bloom[..3].iter().any(|&channel| channel > 0)
            }),
        "bloom must add a glow outside the sprite"
    );

    frame.post.bloom_enabled = false;
    let restored = renderer
        .render_to_rgba8(&frame, None)
        .expect("direct output after bloom");
    assert_eq!(
        restored, unlit,
        "disabled bloom leaves no glow from the preceding frame"
    );
}

#[test]
fn grading_the_black_background_does_not_create_bloom() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        bloom_intensity: 1.0,
        bloom_threshold: 0.1,
        bloom_knee: 0.0,
        exposure: 1.0,
        contrast: 0.5,
        ..Default::default()
    });
    let mut frame = FrameDesc::extract(&world);
    let mut renderer = HeadlessRenderer::new_with_level(160, 100, Some(RenderLevel::Standard))
        .expect("Standard renderer");
    let direct = renderer
        .render_to_rgba8(&frame, None)
        .expect("direct output");
    frame.post.bloom_enabled = true;
    let with_bloom = renderer
        .render_to_rgba8(&frame, None)
        .expect("bloom output");
    assert!(
        direct
            .iter()
            .zip(&with_bloom)
            .all(|(&a, &b)| a.abs_diff(b) <= 1),
        "bloom must not brighten a black background after grading"
    );
}

#[test]
fn zero_bloom_intensity_keeps_a_translucent_sprite_unchanged() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        bloom_intensity: 0.0,
        exposure: 1.0,
        saturation: 1.0,
        vibrance: 0.0,
        contrast: 2.0,
        ..Default::default()
    });
    let sprite = world.spawn();
    world.insert_component(sprite, Transform2D::from_xy(0.0, 0.0).with_scale(2.5, 2.5));
    world.insert_component(
        sprite,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(Color::rgba(1.0, 1.0, 1.0, 0.5), 1.0, Shape2D::Circle)
        },
    );
    let mut frame = FrameDesc::extract(&world);
    let mut renderer = HeadlessRenderer::new_with_level(160, 100, Some(RenderLevel::Standard))
        .expect("Standard renderer");
    let without_bloom = renderer
        .render_to_rgba8(&frame, None)
        .expect("direct output");
    frame.post.bloom_enabled = true;
    let zero_bloom = renderer
        .render_to_rgba8(&frame, None)
        .expect("zero bloom output");
    let center = ((50 * 160) + 80) * 4;
    assert_eq!(
        &zero_bloom[center..center + 4],
        &without_bloom[center..center + 4],
        "zero bloom intensity must not change the translucent sprite"
    );
}

#[test]
fn strong_bloom_keeps_a_saturated_red_background_red() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::rgb(1.0, 0.0, 0.0)),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: true,
        bloom_intensity: 3.0,
        bloom_threshold: 0.1,
        bloom_knee: 0.0,
        exposure: 1.0,
        saturation: 1.0,
        vibrance: 0.22,
        contrast: 1.0,
        ..Default::default()
    });
    let frame = FrameDesc::extract(&world);
    let mut renderer = HeadlessRenderer::new_with_level(160, 100, Some(RenderLevel::Standard))
        .expect("Standard renderer");
    let with_bloom = renderer
        .render_to_rgba8(&frame, None)
        .expect("bloom output");
    let center = ((50 * 160) + 80) * 4;
    let rgb = &with_bloom[center..center + 3];
    assert!(
        rgb[0] > 240 && rgb[1] < 20 && rgb[2] < 20,
        "strong bloom must not reverse red into cyan: {rgb:?}"
    );
}
