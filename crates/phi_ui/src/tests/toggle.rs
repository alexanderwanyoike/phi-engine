use phi_core::App;
use phi_input::{GamepadButton, KeyCode, MouseButton};

use super::focus_support::{app_with, centre_of, events, focused, input, set_pad, tap_key, FRAME};
use super::support::{
    child, layer, layout_of, rect_of, stretched_column, text, toggle, toggle_props, tree_of,
    BUTTON_BACKGROUND, MARK,
};
use crate::{
    Element, ElementId, ElementProps, LayerProps, ShapeKind, SizeToken, ToggleProps, UiColor,
    UiDrawList, UiEvent, UiEventKind, UiLayout, UiRect, UiValue,
};

/// A modal layer with a column of two toggles with labels. The toggles have IDs 3 and 5.
fn settings(first: bool, second: bool) -> Vec<Element> {
    vec![
        layer(LayerProps {
            modal: true,
            ..LayerProps::default()
        }),
        child(1, stretched_column()),
        child(2, toggle(first)),
        child(3, text("Sound", SizeToken::Body)),
        child(2, toggle(second)),
        child(5, text("Subtitles", SizeToken::Body)),
    ]
}

fn change(id: u32, value: bool) -> UiEvent {
    UiEvent {
        id: ElementId(id),
        kind: UiEventKind::Change {
            value: UiValue::Bool(value),
        },
    }
}

fn part_of(layout: &UiLayout, id: u32) -> UiRect {
    layout
        .part(ElementId(id))
        .unwrap_or_else(|| panic!("control {id} has a value part"))
}

#[test]
fn a_toggle_puts_its_box_after_its_label_inside_its_padding() {
    let tree = tree_of(settings(false, true));
    let layout = layout_of(&tree, 1920, 1080);

    let control = rect_of(&layout, 3);
    let label = rect_of(&layout, 4);
    let part = part_of(&layout, 3);
    assert_eq!((part.width, part.height), (28.0, 28.0));
    assert_eq!(part.x + part.width, control.x + control.width - 10.0);
    assert_eq!(part.y + part.height / 2.0, control.y + control.height / 2.0);
    assert_eq!(label.x, control.x + 10.0);
    assert!(
        part.x >= label.x + label.width + 24.0,
        "a gap of 24 units between the label and the box"
    );
}

#[test]
fn a_toggle_that_is_on_draws_a_check_mark_in_its_box_and_one_that_is_off_does_not() {
    let tree = tree_of(settings(false, true));
    let layout = layout_of(&tree, 1920, 1080);

    let draw_list = UiDrawList::build(&tree, &layout, None);

    let shapes: Vec<_> = draw_list.layers[0].shapes().collect();
    let in_part = |id: u32| {
        let part = part_of(&layout, id);
        shapes
            .iter()
            .filter(move |shape| {
                shape.rect.x >= part.x
                    && shape.rect.y >= part.y
                    && shape.rect.x + shape.rect.width <= part.x + part.width
                    && shape.rect.y + shape.rect.height <= part.y + part.height
            })
            .map(|shape| (shape.kind, shape.color))
            .collect::<Vec<_>>()
    };
    let outline = (ShapeKind::Outline { width: 3.0 }, MARK);
    assert_eq!(in_part(3), [outline], "the off toggle has an empty box");
    assert_eq!(in_part(5), [outline, (ShapeKind::Check, MARK)]);
    assert_eq!(shapes[0].kind, ShapeKind::Rect, "the background first");
    assert_eq!(shapes[0].rect, rect_of(&layout, 3));
    assert_eq!(shapes[0].color, BUTTON_BACKGROUND);
}

#[test]
fn the_focused_toggle_has_the_focus_ring() {
    let mut app = app_with(settings(false, true));
    app.tick(FRAME);
    assert_eq!(
        focused(&app),
        Some(3),
        "the modal layer focuses the first toggle"
    );
    let draw_list = app.world.get_resource::<UiDrawList>().unwrap();
    let ring = draw_list.layers[0].shapes().last().unwrap();
    assert_eq!(ring.kind, ShapeKind::Outline { width: 3.0 });
    assert_eq!(ring.corner_radius, 14.0);
}

#[test]
fn accept_on_a_keyboard_or_a_gamepad_changes_the_focused_toggle() {
    let mut app = app_with(settings(false, true));

    tap_key_and_check(&mut app, KeyCode::Enter, change(3, true));
    tap_key_and_check(&mut app, KeyCode::Space, change(3, true));
    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(5));
    set_pad(&mut app, &[GamepadButton::South], &[]);
    app.tick(FRAME);
    assert_eq!(events(&app), [change(5, false)]);
}

fn tap_key_and_check(app: &mut App, key: KeyCode, expected: UiEvent) {
    input(app).set_key(key, true);
    app.tick(FRAME);
    assert_eq!(events(app), [expected], "{key:?}");
    input(app).set_key(key, false);
    app.tick(FRAME);
}

#[test]
fn left_and_right_do_not_change_a_toggle() {
    let mut app = app_with(settings(false, true));
    for key in [KeyCode::Left, KeyCode::Right] {
        input(&mut app).set_key(key, true);
        app.tick(FRAME);
        assert!(events(&app).is_empty(), "{key:?}");
        input(&mut app).set_key(key, false);
        app.tick(FRAME);
    }
}

#[test]
fn a_click_on_a_toggle_changes_it() {
    let mut app = app_with(settings(false, true));
    let point = centre_of(&app, 5);
    input(&mut app).set_mouse_ndc(point);
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(5));

    input(&mut app).set_mouse_button(MouseButton::Left, true);
    app.tick(FRAME);
    assert!(events(&app).is_empty(), "the press alone does nothing");
    input(&mut app).set_mouse_button(MouseButton::Left, false);
    app.tick(FRAME);
    assert_eq!(events(&app), [change(5, false)]);
}

#[test]
fn the_contrast_report_checks_the_box_of_a_toggle_against_its_background() {
    let dim = ElementProps::Toggle(ToggleProps {
        color: UiColor::hex(0x4A5054),
        ..toggle_props(true)
    });
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, dim),
        child(1, toggle(true)),
    ]);

    let report = tree.contrast_report();

    assert_eq!(report.len(), 1);
    assert_eq!(report[0].element.0, 2);
    assert_eq!(report[0].minimum, 3.0);
}
