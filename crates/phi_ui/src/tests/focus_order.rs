use phi_core::App;
use phi_input::{GamepadAxis, GamepadButton, KeyCode};

use super::focus_support::{
    app_with, events, focused, input, menu, set_pad, tap_button, tap_key, tap_stick, FRAME,
};
use super::support::{bar, button, child, layer};
use crate::{
    Align, ButtonProps, ContainerProps, Element, ElementId, ElementProps, LayerProps, UiEvent,
    UiEventKind,
};

#[test]
fn the_arrow_keys_move_the_focus_through_a_column_and_stop_at_its_ends() {
    let mut app = app_with(menu(false, 3));
    assert_eq!(
        focused(&app),
        None,
        "a menu that is not modal waits for the player"
    );

    tap_key(&mut app, KeyCode::Down);
    assert_eq!(
        focused(&app),
        Some(3),
        "the first press focuses the first button"
    );
    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(5));
    tap_key(&mut app, KeyCode::Down);
    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(7));
    tap_key(&mut app, KeyCode::Up);
    assert_eq!(focused(&app), Some(5));
}

#[test]
fn the_d_pad_and_the_left_stick_move_the_focus_as_the_arrow_keys_do() {
    let mut app = app_with(menu(false, 3));

    tap_button(&mut app, GamepadButton::DPadDown);
    tap_button(&mut app, GamepadButton::DPadDown);
    assert_eq!(focused(&app), Some(5));
    // gilrs gives a negative Y value when the player pushes the stick down.
    tap_stick(&mut app, GamepadAxis::LeftStickY, -0.9);
    assert_eq!(focused(&app), Some(7));
    tap_stick(&mut app, GamepadAxis::LeftStickY, 0.9);
    tap_button(&mut app, GamepadButton::DPadUp);
    assert_eq!(focused(&app), Some(3));
}

#[test]
fn left_and_right_move_the_focus_through_a_row() {
    let mut app = app_with(vec![
        layer(LayerProps::default()),
        child(1, ElementProps::Row(ContainerProps::default())),
        child(2, button(false)),
        child(3, bar(100.0, 20.0)),
        child(2, button(false)),
        child(5, bar(100.0, 20.0)),
    ]);

    tap_key(&mut app, KeyCode::Right);
    tap_key(&mut app, KeyCode::Right);
    assert_eq!(focused(&app), Some(5));
    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(5), "no button is below");
    tap_key(&mut app, KeyCode::Left);
    assert_eq!(focused(&app), Some(3));
}

/// The ids of the buttons that `sized_buttons` makes.
const SIZED: [u32; 4] = [3, 5, 7, 9];

/// One button for each size in a container. The bar in each button gives the size.
fn sized_buttons(container: ElementProps, sizes: [(f32, f32); 4]) -> Vec<Element> {
    let mut elements = vec![layer(LayerProps::default()), child(1, container)];
    for (id, (width, height)) in SIZED.into_iter().zip(sizes) {
        elements.push(child(2, button(false)));
        elements.push(child(id, bar(width, height)));
    }
    elements
}

/// The focus after each tap of the keys.
fn visit(app: &mut App, keys: &[KeyCode]) -> Vec<Option<u32>> {
    keys.iter()
        .map(|&key| {
            tap_key(app, key);
            focused(app)
        })
        .collect()
}

#[test]
fn up_and_down_visit_each_button_of_a_column_in_order_with_any_widths() {
    for align in [Align::Start, Align::Center, Align::End] {
        let column = ElementProps::Column(ContainerProps {
            gap: 12.0,
            align,
            ..ContainerProps::default()
        });
        let sizes = [(100.0, 20.0), (400.0, 20.0), (100.0, 20.0), (250.0, 20.0)];
        let mut app = app_with(sized_buttons(column, sizes));

        assert_eq!(
            visit(&mut app, &[KeyCode::Down; 4]),
            SIZED.map(Some),
            "{align:?}"
        );
        assert_eq!(
            visit(&mut app, &[KeyCode::Up; 3]),
            [Some(7), Some(5), Some(3)],
            "{align:?}"
        );
    }
}

#[test]
fn left_and_right_visit_each_button_of_a_row_in_order_with_any_heights() {
    for align in [Align::Start, Align::Center, Align::End] {
        let row = ElementProps::Row(ContainerProps {
            gap: 12.0,
            align,
            ..ContainerProps::default()
        });
        let sizes = [(60.0, 20.0), (60.0, 200.0), (60.0, 20.0), (60.0, 120.0)];
        let mut app = app_with(sized_buttons(row, sizes));

        assert_eq!(
            visit(&mut app, &[KeyCode::Right; 4]),
            SIZED.map(Some),
            "{align:?}"
        );
        assert_eq!(
            visit(&mut app, &[KeyCode::Left; 3]),
            [Some(7), Some(5), Some(3)],
            "{align:?}"
        );
    }
}

#[test]
fn a_direction_in_a_grid_goes_to_the_nearest_button_of_the_next_row_or_column() {
    let row = || {
        ElementProps::Row(ContainerProps {
            gap: 12.0,
            ..ContainerProps::default()
        })
    };
    let mut elements = vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Column(ContainerProps {
                gap: 12.0,
                ..ContainerProps::default()
            }),
        ),
    ];
    // The buttons of the first row are 4, 6 and 8, and of the second row 11, 13 and 15.
    for row_id in [3, 10] {
        elements.push(child(2, row()));
        for button_id in [row_id + 1, row_id + 3, row_id + 5] {
            elements.push(child(row_id, button(false)));
            elements.push(child(button_id, bar(100.0, 20.0)));
        }
    }
    let mut app = app_with(elements);

    let keys = [
        KeyCode::Down,
        KeyCode::Right,
        KeyCode::Down,
        KeyCode::Right,
        KeyCode::Up,
        KeyCode::Left,
    ];
    assert_eq!(visit(&mut app, &keys), [4, 6, 13, 15, 8, 6].map(Some));
}

#[test]
fn of_two_buttons_at_the_same_distance_the_one_nearer_the_line_of_the_start_wins() {
    let mut app = app_with(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Column(ContainerProps {
                gap: 12.0,
                ..ContainerProps::default()
            }),
        ),
        child(2, button(false)),
        child(3, bar(400.0, 20.0)),
        child(
            2,
            ElementProps::Row(ContainerProps {
                gap: 12.0,
                ..ContainerProps::default()
            }),
        ),
        child(5, button(false)),
        child(6, bar(100.0, 20.0)),
        child(5, button(false)),
        child(8, bar(100.0, 20.0)),
    ]);

    // Both narrow buttons are under the wide one, and the centre of 8 is nearer its centre.
    let keys = [KeyCode::Down, KeyCode::Down, KeyCode::Left, KeyCode::Up];
    assert_eq!(visit(&mut app, &keys), [3, 8, 6, 3].map(Some));
}

#[test]
fn a_button_with_no_size_is_not_its_own_neighbour() {
    let ElementProps::Button(props) = button(false) else {
        unreachable!("button gives a button");
    };
    let empty = ElementProps::Button(ButtonProps {
        padding: 0.0,
        ..props
    });
    let mut app = app_with(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Column(ContainerProps {
                gap: 12.0,
                ..ContainerProps::default()
            }),
        ),
        child(2, button(false)),
        child(3, bar(100.0, 20.0)),
        child(2, empty),
        child(2, button(false)),
        child(6, bar(100.0, 20.0)),
    ]);

    let keys = [KeyCode::Down, KeyCode::Down, KeyCode::Down, KeyCode::Up];
    assert_eq!(visit(&mut app, &keys), [3, 5, 6, 5].map(Some));
}

#[test]
fn the_focus_skips_a_disabled_button() {
    let mut elements = menu(false, 3);
    elements[4] = child(2, button(true));
    let mut app = app_with(elements);

    tap_key(&mut app, KeyCode::Down);
    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(7));
}

#[test]
fn accept_presses_the_focused_button_with_enter_space_or_south() {
    let mut app = app_with(menu(false, 2));
    let press = |id| UiEvent {
        id: ElementId(id),
        kind: UiEventKind::Press,
    };

    tap_key(&mut app, KeyCode::Enter);
    assert!(events(&app).is_empty(), "no button has the focus");

    tap_key(&mut app, KeyCode::Down);
    input_press(&mut app, KeyCode::Enter);
    assert_eq!(events(&app), [press(3)]);
    app.tick(FRAME);
    assert!(events(&app).is_empty(), "a held key presses once");
    input(&mut app).set_key(KeyCode::Enter, false);

    tap_key(&mut app, KeyCode::Down);
    input_press(&mut app, KeyCode::Space);
    assert_eq!(events(&app), [press(5)]);

    tap_key(&mut app, KeyCode::Space);
    set_pad(&mut app, &[GamepadButton::South], &[]);
    app.tick(FRAME);
    assert_eq!(events(&app), [press(5)]);
}

/// Presses a key and runs one frame, and keeps the key down.
fn input_press(app: &mut App, key: KeyCode) {
    input(app).set_key(key, true);
    app.tick(FRAME);
}

#[test]
fn tab_does_not_move_the_focus() {
    let mut app = app_with(menu(false, 2));
    tap_key(&mut app, KeyCode::Tab);
    assert_eq!(focused(&app), None);
}

#[test]
fn a_focused_button_that_is_disabled_or_removed_loses_the_focus_and_cannot_be_pressed() {
    let mut app = app_with(menu(false, 2));
    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(3));

    let tree = app.world.get_resource_mut::<crate::UiTree>().unwrap();
    tree.update(ElementId(3), button(true)).unwrap();
    tap_key(&mut app, KeyCode::Enter);
    assert_eq!(focused(&app), None);
    assert!(events(&app).is_empty());

    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(5));
    let tree = app.world.get_resource_mut::<crate::UiTree>().unwrap();
    tree.remove(ElementId(5)).unwrap();
    app.tick(FRAME);
    assert_eq!(focused(&app), None);
}
