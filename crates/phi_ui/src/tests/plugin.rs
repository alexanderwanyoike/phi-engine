use std::cell::Cell;
use std::rc::Rc;

use phi_core::{App, Stage, Vec2};
use phi_input::{GamepadBackend, InputPlugin, InputState};

use super::support::{bar, child, layer};
use crate::{
    ElementId, ElementProps, LayerProps, UiDrawList, UiPlugin, UiRect, UiShape, UiTree, UiViewport,
};

fn first_shape(app: &App) -> Option<UiShape> {
    let draw_list = app.world.get_resource::<UiDrawList>()?;
    draw_list.layers.first()?.shapes().next().copied()
}

#[test]
fn the_plugin_updates_the_draw_list_after_the_tree_or_the_window_changed() {
    let mut app = App::new();
    app.add_plugin(UiPlugin);
    let tree = app
        .world
        .get_resource_mut::<UiTree>()
        .expect("the plugin adds the tree");
    tree.insert(ElementId(1), layer(LayerProps::default()))
        .expect("a layer is valid");
    tree.insert(ElementId(2), child(1, bar(200.0, 40.0)))
        .expect("a bar is valid");

    app.tick(1.0 / 60.0);
    assert_eq!(
        first_shape(&app).map(|shape| shape.rect),
        Some(UiRect::new(32.0, 32.0, 200.0, 40.0))
    );

    app.world.insert_resource(UiViewport::new(3840, 2160, 1.0));
    app.tick(1.0 / 60.0);
    assert_eq!(
        first_shape(&app).map(|shape| shape.rect),
        Some(UiRect::new(64.0, 64.0, 400.0, 80.0))
    );
}

/// The width of the filled part of the first bar. The shapes of a bar are its track and then
/// its filled part.
fn filled_width(app: &App) -> Option<f32> {
    let draw_list = app.world.get_resource::<UiDrawList>()?;
    Some(draw_list.layers.first()?.shapes().nth(1)?.rect.width)
}

#[test]
fn the_plugin_updates_the_draw_list_after_the_value_of_a_bar_changed() {
    let mut app = App::new();
    app.add_plugin(UiPlugin);
    let tree = app
        .world
        .get_resource_mut::<UiTree>()
        .expect("the plugin adds the tree");
    tree.insert(ElementId(1), layer(LayerProps::default()))
        .expect("a layer is valid");
    tree.insert(ElementId(2), child(1, bar(200.0, 40.0)))
        .expect("a bar is valid");
    app.tick(1.0 / 60.0);
    assert_eq!(filled_width(&app), Some(100.0));

    let mut emptier = bar(200.0, 40.0);
    if let ElementProps::Bar(props) = &mut emptier {
        props.value = 0.25;
    }
    app.world
        .get_resource_mut::<UiTree>()
        .expect("the plugin adds the tree")
        .update(ElementId(2), emptier)
        .expect("the bar exists");
    app.tick(1.0 / 60.0);

    assert_eq!(filled_width(&app), Some(50.0));
}

#[test]
fn the_plugin_binds_the_ui_actions_also_when_the_input_comes_after_it() {
    let mut app = App::new();
    app.add_plugin(UiPlugin);
    app.insert_resource(phi_input::InputState::default());
    app.startup();

    let input = app.world.get_resource::<phi_input::InputState>().unwrap();
    for action in crate::UiAction::names() {
        assert!(input.map.actions.contains_key(action), "{action}");
    }
}

#[test]
fn a_modal_layer_hides_the_mouse_movement_before_the_first_fixed_step_of_the_frame() {
    let mut app = App::new();
    app.add_plugin(InputPlugin::default()).add_plugin(UiPlugin);
    app.world.remove_resource::<GamepadBackend>();
    let step_movement = Rc::new(Cell::new(None));
    let seen = Rc::clone(&step_movement);
    app.add_system(Stage::FixedUpdate, move |world| {
        seen.set(
            world
                .get_resource::<InputState>()
                .map(InputState::step_mouse_delta),
        );
    });
    app.world
        .get_resource_mut::<UiTree>()
        .unwrap()
        .insert(
            ElementId(1),
            layer(LayerProps {
                modal: true,
                ..LayerProps::default()
            }),
        )
        .expect("the layer is valid");
    app.tick(1.0 / 60.0);

    app.world
        .get_resource_mut::<InputState>()
        .unwrap()
        .add_mouse_motion(Vec2::new(5.0, 0.0));
    step_movement.set(None);
    app.tick(1.0 / 60.0);
    assert_eq!(step_movement.get(), Some(Vec2::ZERO));
}
