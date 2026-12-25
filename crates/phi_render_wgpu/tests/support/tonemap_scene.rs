use phi_core::{Color, Transform2D, World};
use phi_render::FrameDesc;
use phi_scene::{Camera2D, PostProcessSettings, Shape2D, Sprite2D, Tonemap};

pub fn color_scene(tonemap: Tonemap, bloom_enabled: bool) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        half_height: 4.0,
        clear: phi_scene::CameraClear::Color(Color::rgb(0.08, 0.09, 0.1)),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        tonemap,
        bloom_enabled,
        exposure: 1.0,
        saturation: 1.0,
        contrast: 1.0,
        vibrance: 0.0,
        ..Default::default()
    });
    for (x, y, color, energy) in [
        (-3.5, 1.5, Color::rgb(1.0, 0.12, 0.05), 3.5),
        (0.0, 1.5, Color::rgb(0.05, 1.0, 0.4), 3.0),
        (3.5, 1.5, Color::rgb(0.1, 0.3, 1.0), 4.0),
        (-3.5, -1.5, Color::rgb(0.1, 0.1, 0.1), 1.0),
        (0.0, -1.5, Color::rgb(0.5, 0.5, 0.5), 1.0),
        (3.5, -1.5, Color::WHITE, 2.0),
    ] {
        let sprite = world.spawn();
        world.insert_component(sprite, Transform2D::from_xy(x, y).with_scale(2.4, 2.4));
        world.insert_component(
            sprite,
            Sprite2D {
                shape_half_size: 0.82,
                ..Sprite2D::new(color, energy, Shape2D::Quad)
            },
        );
    }
    FrameDesc::extract(&world)
}
