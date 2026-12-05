use phi_core::{Color, Transform2D, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_cpu::CpuRenderer;
use phi_scene::{Camera2D, PostProcessSettings, Shape2D, Sprite2D};

#[test]
fn the_half_size_scene_draws_a_sprite_and_bloom_at_output_size() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        show_grid: false,
        clear_color: Color::BLACK,
        ..Default::default()
    });
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::from_xy(0.0, 0.0).with_scale(2.5, 2.5));
    world.insert_component(
        entity,
        Sprite2D::neon(Color::NEON_CYAN, 3.2, Shape2D::Circle),
    );
    let mut frame = FrameDesc::extract(&world);
    let mut renderer = CpuRenderer::new(320, 180).expect("CPU renderer");
    assert_eq!(renderer.scene_dimensions(), (160, 90));
    assert_eq!(renderer.dimensions(), (320, 180));

    renderer.render(&frame, None).expect("bloom frame");
    let bloom = renderer.rgba().to_vec();
    let centre = (90 * 320 + 160) * 4;
    assert!(bloom[centre + 1] > 180 && bloom[centre + 2] > 180);
    frame.post = PostProcessSettings {
        bloom_enabled: false,
        ..frame.post
    };
    renderer.render(&frame, None).expect("frame without bloom");
    let outside = (90 * 320 + 185) * 4;
    assert!(
        bloom[outside + 1] > renderer.rgba()[outside + 1],
        "the bloom curve lights the pixels outside the sprite"
    );

    assert_eq!(renderer.stats().level, RenderLevel::Basic);
    assert_eq!(renderer.stats().pipelines_made_during_play, 0);
}

#[test]
fn a_legacy_camera_flag_does_not_draw_game_content() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        show_grid: false,
        clear_color: Color::BLACK,
        ..Default::default()
    });
    let mut frame = FrameDesc::extract(&world);
    frame.post.bloom_enabled = false;
    let mut renderer = CpuRenderer::new(80, 64).expect("CPU renderer");
    renderer.render(&frame, None).expect("plain scene");
    let plain = renderer.rgba().to_vec();

    frame.camera_2d.show_grid = true;
    renderer.render(&frame, None).expect("legacy flag scene");
    assert!(
        renderer.rgba() == plain,
        "the camera flag inserted a grid that the game did not supply"
    );
}
