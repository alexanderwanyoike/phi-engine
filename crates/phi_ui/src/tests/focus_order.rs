use phi_core::App;
use phi_input::{GamepadAxis, GamepadButton, KeyCode};

use super::focus_support::{
    app_with, events, focused, input, menu, set_pad, tap_button, tap_key, tap_stick, FRAME,
};
use super::support::{bar, button, child, layer};
use crate::{ContainerProps, ElementId, ElementProps, LayerProps, UiEvent, UiEventKind};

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
