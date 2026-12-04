//! The frame and the fonts that `with_frame` gives a renderer.

use phi_core::{Transform2D, World};
use phi_render::{with_frame, FrameDesc};
use phi_scene::Sprite2D;
use phi_ui::UiFonts;

fn world_with_a_sprite() -> World {
    let mut world = World::new();
    let sprite = world.spawn();
    world.insert_component(sprite, Transform2D::default());
    world.insert_component(sprite, Sprite2D::default());
    world
}

#[test]
fn before_the_first_tick_the_renderer_gets_the_world_as_it_is_now() {
    let mut world = world_with_a_sprite();

    let sprites = with_frame(&mut world, |frame, _| frame.sprites.len());

    assert_eq!(sprites, 1);
}

#[test]
fn the_renderer_gets_the_frame_of_the_last_tick_and_the_fonts() {
    let mut world = World::new();
    world.insert_resource(FrameDesc::extract(&world_with_a_sprite()));
    world.insert_resource(UiFonts::new());

    let drawn = with_frame(&mut world, |frame, fonts| {
        (frame.sprites.len(), fonts.is_some())
    });

    assert_eq!(drawn, (1, true), "the frame of the tick and the fonts");
    assert!(
        world.get_resource::<UiFonts>().is_some(),
        "the fonts did not go back into the world"
    );
}
