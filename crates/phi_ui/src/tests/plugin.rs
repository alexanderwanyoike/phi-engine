use phi_core::App;

use super::support::{bar, child, layer};
use crate::{ElementId, LayerProps, UiDrawList, UiPlugin, UiRect, UiShape, UiTree, UiViewport};

fn first_shape(app: &App) -> Option<UiShape> {
    let draw_list = app.world.get_resource::<UiDrawList>()?;
    draw_list.layers.first()?.shapes.first().copied()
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
