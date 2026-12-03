//! Tests a tap that goes down and up before one frame update, as a quick tap on a slow
//! frame does.

use phi_core::App;
use phi_input::{GamepadButton, KeyCode, MouseButton};

use super::focus_support::{app_with, centre_of, events, focused, input, menu, set_pad, FRAME};
use crate::{ElementId, UiEvent, UiEventKind};

fn press(id: u32) -> UiEvent {
    UiEvent {
        id: ElementId(id),
        kind: UiEventKind::Press,
    }
}

fn quick_key_tap(app: &mut App, key: KeyCode) {
    input(app).set_key(key, true);
    input(app).set_key(key, false);
    app.tick(FRAME);
}

#[test]
fn a_quick_key_tap_moves_the_focus_and_presses_the_focused_button() {
    let mut app = app_with(menu(false, 3));

    quick_key_tap(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(3));
    app.tick(FRAME);
    quick_key_tap(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(5));
    app.tick(FRAME);

    quick_key_tap(&mut app, KeyCode::Enter);
    assert_eq!(events(&app), [press(5)]);
}

#[test]
fn a_quick_gamepad_tap_presses_the_focused_button() {
    let mut app = app_with(menu(true, 2));

    set_pad(&mut app, &[GamepadButton::South], &[]);
    set_pad(&mut app, &[], &[]);
    app.tick(FRAME);
    assert_eq!(events(&app), [press(3)]);
}

#[test]
fn a_quick_click_presses_the_button_under_the_mouse() {
    let mut app = app_with(menu(false, 2));
    let point = centre_of(&app, 5);
    input(&mut app).set_mouse_ndc(point);
    app.tick(FRAME);

    input(&mut app).set_mouse_button(MouseButton::Left, true);
    input(&mut app).set_mouse_button(MouseButton::Left, false);
    app.tick(FRAME);
    app.tick(FRAME);
    assert_eq!(events(&app), [press(5)], "the click ends in the next frame");
}
