//! The extract step in the frame of an app.

use phi_core::{App, Stage, Transform2D};
use phi_render::{FrameDesc, RenderPlugin};
use phi_scene::Sprite2D;
use phi_ui::{
    Element, ElementId, ElementProps, LayerProps, OwnerId, UiDrawList, UiPlugin, UiTree, UiViewport,
};

#[test]
fn each_tick_writes_the_frame_after_the_update_and_the_interface_layout() {
    let mut app = App::new();
    app.add_plugin(UiPlugin).add_plugin(RenderPlugin);
    app.world.insert_resource(UiViewport::new(640, 360, 1.0));
    let sprite = app.world.spawn();
    app.world.insert_component(sprite, Transform2D::default());
    app.world.insert_component(sprite, Sprite2D::default());
    app.add_system(Stage::Update, move |world| {
        if let Some(transform) = world.get_component_mut::<Transform2D>(sprite) {
            transform.position.x += 1.0;
        }
    });
    app.world
        .get_resource_mut::<UiTree>()
        .expect("the plugin adds the tree")
        .insert(
            ElementId(1),
            Element {
                parent: None,
                owner: OwnerId(1),
                props: ElementProps::Layer(LayerProps::default()),
            },
        )
        .expect("a layer is valid");

    app.tick(1.0 / 60.0);

    let frame = app
        .world
        .get_resource::<FrameDesc>()
        .expect("the tick wrote the frame");
    assert_eq!(
        frame.sprites[0].transform.position.x, 1.0,
        "the frame is from before the update"
    );
    let draw_list = app.world.get_resource::<UiDrawList>().expect("a draw list");
    assert_eq!(draw_list.layers.len(), 1, "no layer to check");
    assert_eq!(
        &frame.ui.draw_list, draw_list,
        "the frame is from before the interface layout"
    );
}

#[test]
fn removing_a_local_transform_removes_the_sprite_from_the_next_frame() {
    use phi_scene::{set_parent, GlobalTransform2D, KeepTransform, ScenePlugin};

    let mut app = App::new();
    let parent = app.world.spawn();
    app.world.insert_component(parent, Transform2D::default());
    app.add_system(Stage::PostUpdate, move |world| {
        world
            .get_component_mut::<Transform2D>(parent)
            .unwrap()
            .position
            .x = 3.0;
    });
    app.add_plugin(ScenePlugin).add_plugin(RenderPlugin);
    let sprite = app.world.spawn();
    app.world.insert_component(sprite, Transform2D::default());
    app.world.insert_component(sprite, Sprite2D::default());
    set_parent(&mut app.world, sprite, Some(parent), KeepTransform::Local).unwrap();
    app.tick(1.0 / 60.0);

    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    assert_eq!(frame.sprites.len(), 1);
    assert_eq!(frame.sprites[0].transform.position.x, 3.0);

    app.world.remove_component::<Transform2D>(sprite);
    app.tick(1.0 / 60.0);

    assert!(app
        .world
        .get_component::<GlobalTransform2D>(sprite)
        .is_none());
    assert!(app
        .world
        .get_resource::<FrameDesc>()
        .unwrap()
        .sprites
        .is_empty());
}
