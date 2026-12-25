//! A shape sprite fills its half size on Full and Standard, as on Basic.

use phi_core::{Color, Transform2D, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera2D, PostProcessSettings, Shape2D, Sprite2D};

const CYAN: Color = Color::rgb(0.08, 0.92, 1.0);

/// The green channel on the middle row at each world x, for a quad shape at a scale of 1.
fn row(level: RenderLevel, half_size: f32, xs: [f32; 2]) -> [u8; 2] {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        half_height: 2.0,
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::from_xy(0.0, 0.0));
    world.insert_component(
        entity,
        Sprite2D {
            shape_half_size: half_size,
            // No halo, so that only the shape lights the pixels.
            ..Sprite2D::new(CYAN, 0.8, Shape2D::Quad)
        },
    );
    let mut renderer =
        HeadlessRenderer::new_with_level(128, 128, Some(level)).expect("headless renderer");
    let rgba = renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .expect("2D frame");
    xs.map(|world_x| {
        let x = (64.0 + world_x * 32.0) as usize;
        rgba[(64 * 128 + x) * 4 + 1]
    })
}

#[test]
fn a_shape_sprite_fills_its_half_size_at_a_scale_of_1_on_full_and_standard() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let [inside, outside] = row(level, 1.0, [0.9, 1.1]);
        assert!(inside > 100, "{level:?}: the shape fills x = 0.9: {inside}");
        assert!(
            outside < 10,
            "{level:?}: the shape stops before x = 1.1: {outside}"
        );
        let [inside, outside] = row(level, 0.5, [0.4, 0.6]);
        assert!(
            inside > 100,
            "{level:?}: half size 0.5 fills x = 0.4: {inside}"
        );
        assert!(
            outside < 10,
            "{level:?}: half size 0.5 stops before x = 0.6: {outside}"
        );
    }
}
