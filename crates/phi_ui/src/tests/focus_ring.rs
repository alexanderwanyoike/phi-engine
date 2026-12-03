use phi_core::{App, Stage};
use phi_input::KeyCode;

use super::focus_support::{app_with, menu, tap_key, FRAME};
use super::support::button;
use crate::{
    ElementId, ShapeKind, UiColor, UiDrawList, UiLayout, UiRect, UiShape, UiTree, UiViewport,
};

/// The last shape of the top layer, where the focus ring draws.
fn last_shape(app: &App) -> UiShape {
    let draw_list = app.world.get_resource::<UiDrawList>().unwrap();
    let layer = draw_list.layers.last().expect("the menu draws");
    *layer.shapes.last().expect("the menu has shapes")
}

fn rect_of(app: &App, id: u32) -> UiRect {
    let layout = app.world.get_resource::<UiLayout>().unwrap();
    layout.rect(ElementId(id)).unwrap()
}

/// The rectangle 6 units larger on each side: a 3-unit gap and a 3-unit ring.
fn ring_around(rect: UiRect, scale: f32) -> UiRect {
    let grow = 6.0 * scale;
    UiRect::new(
        rect.x - grow,
        rect.y - grow,
        rect.width + 2.0 * grow,
        rect.height + 2.0 * grow,
    )
}

#[test]
fn the_focused_button_has_a_3_unit_ring_with_a_3_unit_gap() {
    let mut app = app_with(menu(true, 2));
    app.tick(FRAME);

    let ring = last_shape(&app);
    assert_eq!(ring.kind, ShapeKind::Outline { width: 3.0 });
    assert_eq!(ring.rect, ring_around(rect_of(&app, 3), 1.0));
    assert_eq!(ring.color, UiColor::hex(0xF2C46B));
    assert_eq!(
        ring.corner_radius, 14.0,
        "the corner radius of the button and 6"
    );

    tap_key(&mut app, KeyCode::Down);
    assert_eq!(last_shape(&app).rect, ring_around(rect_of(&app, 5), 1.0));
}

#[test]
fn the_focus_ring_follows_the_scale() {
    let mut app = app_with(menu(true, 2));
    app.world.insert_resource(UiViewport::new(3840, 2160, 1.0));
    app.tick(FRAME);
    app.tick(FRAME);

    let ring = last_shape(&app);
    assert_eq!(ring.kind, ShapeKind::Outline { width: 6.0 });
    assert_eq!(ring.rect, ring_around(rect_of(&app, 3), 2.0));
    assert_eq!(ring.corner_radius, 28.0);
}

#[test]
fn no_button_has_a_ring_without_the_focus() {
    let app = app_with(menu(false, 2));
    let draw_list = app.world.get_resource::<UiDrawList>().unwrap();
    let outlines = draw_list.layers[0]
        .shapes
        .iter()
        .filter(|shape| matches!(shape.kind, ShapeKind::Outline { .. }))
        .count();
    assert_eq!(outlines, 0);
}

#[test]
fn a_button_that_a_script_disables_loses_its_ring_in_the_same_frame() {
    let mut app = app_with(menu(true, 2));
    app.tick(FRAME);
    assert_eq!(last_shape(&app).kind, ShapeKind::Outline { width: 3.0 });

    // The scripts change the tree in Update, after the focus moved in PreUpdate.
    app.add_system(Stage::Update, |world| {
        let tree = world.get_resource_mut::<UiTree>().unwrap();
        tree.update(ElementId(3), button(true))
            .expect("button 3 exists");
    });
    app.tick(FRAME);

    let draw_list = app.world.get_resource::<UiDrawList>().unwrap();
    let rings = draw_list
        .layers
        .iter()
        .flat_map(|layer| &layer.shapes)
        .filter(|shape| matches!(shape.kind, ShapeKind::Outline { .. }))
        .count();
    assert_eq!(rings, 0);
}
