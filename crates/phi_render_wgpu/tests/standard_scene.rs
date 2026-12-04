//! Render the Standard scene both directly and with bloom.

use phi_core::{Color, Transform2D, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera2D, PostProcessSettings, Shape2D, Sprite2D};

#[test]
fn standard_draws_a_sprite_and_restores_the_picture_when_bloom_is_disabled() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        show_grid: false,
        clear_color: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let sprite = world.spawn();
    world.insert_component(sprite, Transform2D::from_xy(0.0, 0.0).with_scale(2.5, 2.5));
    world.insert_component(
        sprite,
        Sprite2D::neon(Color::NEON_CYAN, 3.2, Shape2D::Circle),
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
        lit.chunks_exact(4)
            .zip(unlit.chunks_exact(4))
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
