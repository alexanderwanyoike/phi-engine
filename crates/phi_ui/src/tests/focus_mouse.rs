use phi_core::{App, Vec2};
use phi_input::{InputDevice, InputPhase, KeyCode, MouseButton};

use super::focus_support::{app_with, centre_of, events, focused, input, menu, tap_key, FRAME};
use super::support::{bar, button, child, layer};
use crate::{ElementId, LayerProps, UiEvent, UiEventKind, UiViewport};

fn move_mouse_to(app: &mut App, id: u32) {
    let point = centre_of(app, id);
    input(app).set_mouse_ndc(point);
    app.tick(FRAME);
}

fn set_left(app: &mut App, down: bool) {
    input(app).set_mouse_button(MouseButton::Left, down);
    app.tick(FRAME);
}

fn press(id: u32) -> UiEvent {
    UiEvent {
        id: ElementId(id),
        kind: UiEventKind::Press,
    }
}

#[test]
fn the_mouse_moves_the_focus_to_the_button_under_it() {
    let mut app = app_with(menu(false, 3));

    move_mouse_to(&mut app, 5);
    assert_eq!(focused(&app), Some(5));
    assert_eq!(
        input(&mut app).snapshot(InputPhase::Frame).last_device,
        InputDevice::Mouse
    );

    tap_key(&mut app, KeyCode::Down);
    assert_eq!(
        focused(&app),
        Some(7),
        "a mouse that does not move keeps no focus"
    );

    input(&mut app).set_mouse_ndc(Vec2::new(0.9, -0.9));
    app.tick(FRAME);
    assert_eq!(
        focused(&app),
        Some(7),
        "a mouse over no button keeps the focus"
    );
}

#[test]
fn a_click_presses_a_button_when_the_press_and_the_release_are_on_it() {
    let mut app = app_with(menu(false, 3));
    move_mouse_to(&mut app, 3);

    set_left(&mut app, true);
    assert!(events(&app).is_empty(), "the press alone does nothing");
    set_left(&mut app, false);
    assert_eq!(events(&app), [press(3)]);
}

#[test]
fn a_click_that_leaves_the_button_before_the_release_presses_nothing() {
    let mut app = app_with(menu(false, 3));
    move_mouse_to(&mut app, 3);

    set_left(&mut app, true);
    move_mouse_to(&mut app, 5);
    set_left(&mut app, false);
    assert!(events(&app).is_empty());

    move_mouse_to(&mut app, 7);
    set_left(&mut app, true);
    move_mouse_to(&mut app, 5);
    move_mouse_to(&mut app, 7);
    set_left(&mut app, false);
    assert_eq!(
        events(&app),
        [press(7)],
        "a press and a release on the same button"
    );
}

#[test]
fn a_click_outside_the_buttons_presses_nothing() {
    let mut app = app_with(menu(false, 3));
    input(&mut app).set_mouse_ndc(Vec2::new(0.9, -0.9));
    app.tick(FRAME);

    set_left(&mut app, true);
    set_left(&mut app, false);
    assert!(events(&app).is_empty());
    assert_eq!(focused(&app), None);
}

#[test]
fn a_new_window_size_under_a_mouse_that_does_not_move_keeps_the_focus() {
    let mut app = app_with(menu(false, 3));
    move_mouse_to(&mut app, 3);
    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(5));

    app.world.insert_resource(UiViewport::new(1280, 720, 1.0));
    app.tick(FRAME);
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(5));
}

#[test]
fn a_click_on_a_disabled_button_presses_nothing() {
    let mut elements = menu(false, 2);
    elements[2] = super::support::child(2, super::support::button(true));
    let mut app = app_with(elements);
    move_mouse_to(&mut app, 3);

    set_left(&mut app, true);
    set_left(&mut app, false);
    assert!(events(&app).is_empty());
    assert_eq!(focused(&app), None);
}

#[test]
fn the_mouse_takes_the_top_drawn_button_where_a_bloom_layer_with_a_higher_order_is_under_it() {
    let mut app = app_with(vec![
        layer(LayerProps {
            order: 1,
            bloom: true,
            ..LayerProps::default()
        }),
        child(1, button(false)),
        child(2, bar(200.0, 20.0)),
        layer(LayerProps::default()),
        child(4, button(false)),
        child(5, bar(200.0, 20.0)),
    ]);
    assert_eq!(
        centre_of(&app, 2),
        centre_of(&app, 5),
        "the buttons overlap"
    );

    move_mouse_to(&mut app, 5);
    assert_eq!(focused(&app), Some(5));
}
