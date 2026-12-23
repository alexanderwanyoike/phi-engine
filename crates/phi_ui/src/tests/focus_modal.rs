use phi_core::{App, Vec2};
use phi_input::{Cursor, CursorMode, CursorState, KeyCode, MouseButton};

use super::focus_support::{app_with, centre_of, events, focused, input, tap_key, FRAME};
use super::support::{bar, button, child, layer};
use crate::{
    Anchor, ContainerProps, Element, ElementId, ElementProps, LayerProps, UiEvent, UiEventKind,
    UiTree, UiViewport,
};

fn modal_layer(visible: bool) -> LayerProps {
    LayerProps {
        anchor: Anchor::Center,
        modal: true,
        visible,
        ..LayerProps::default()
    }
}

/// A HUD with button 2 at the top left, and a modal menu, layer 4, with buttons 6 and 8.
fn hud_and_menu() -> Vec<Element> {
    vec![
        layer(LayerProps::default()),
        child(1, button(false)),
        child(2, bar(200.0, 20.0)),
        layer(modal_layer(true)),
        child(4, ElementProps::Column(ContainerProps::default())),
        child(5, button(false)),
        child(6, bar(200.0, 20.0)),
        child(5, button(false)),
        child(8, bar(200.0, 20.0)),
    ]
}

/// The app after the frame that gives the modal menu the focus.
fn app() -> App {
    let mut app = app_with(hud_and_menu());
    app.tick(FRAME);
    app
}

fn show_menu(app: &mut App, visible: bool) {
    let tree = app.world.get_resource_mut::<UiTree>().unwrap();
    tree.update(ElementId(4), ElementProps::Layer(modal_layer(visible)))
        .expect("the menu layer exists");
    app.tick(FRAME);
}

fn light(app: &mut App) -> bool {
    input(app).is_action_pressed("light")
}

#[test]
fn a_visible_modal_layer_gives_the_focus_to_its_first_button() {
    let app = app();
    assert_eq!(focused(&app), Some(6));
}

#[test]
fn keys_and_the_mouse_cannot_move_the_focus_out_of_a_modal_layer() {
    let mut app = app();
    let hud_button = centre_of(&app, 2);

    tap_key(&mut app, KeyCode::Up);
    tap_key(&mut app, KeyCode::Left);
    assert_eq!(focused(&app), Some(6));

    input(&mut app).set_mouse_ndc(hud_button);
    app.tick(FRAME);
    input(&mut app).set_mouse_button(MouseButton::Left, true);
    app.tick(FRAME);
    input(&mut app).set_mouse_button(MouseButton::Left, false);
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(6));
    assert!(events(&app).is_empty());
}

#[test]
fn the_focus_leaves_a_modal_layer_that_hides() {
    let mut app = app();

    show_menu(&mut app, false);
    assert_eq!(focused(&app), None, "a HUD does not take the focus alone");

    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(2));
}

/// The player leaves the mouse on button 8, and the menu hides. The menu shows again with a new
/// window size, which moves the window under the mouse. The window then gives the new place of
/// the mouse, which is on button 8 again.
#[test]
fn a_modal_layer_that_shows_with_a_new_window_size_gives_the_focus_to_its_first_button() {
    let mut app = app();
    let button = centre_of(&app, 8);
    input(&mut app).set_mouse_ndc(button);
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(8));
    show_menu(&mut app, false);

    app.world.insert_resource(UiViewport::new(1280, 720, 1.0));
    show_menu(&mut app, true);
    let place = centre_of(&app, 8);
    input(&mut app).place_mouse_ndc(place);
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(6));

    input(&mut app).set_mouse_ndc(place + Vec2::new(0.001, 0.0));
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(8), "a real move still gives the focus");
}

#[test]
fn a_press_under_a_modal_layer_does_not_reach_the_game_until_the_player_releases_it() {
    let mut app = app();

    input(&mut app).set_key(KeyCode::Space, true);
    app.tick(FRAME);
    assert!(!light(&mut app), "the menu holds back the game action");
    assert_eq!(
        events(&app),
        [UiEvent {
            id: ElementId(6),
            kind: UiEventKind::Press,
        }]
    );

    show_menu(&mut app, false);
    app.tick(FRAME);
    assert!(!light(&mut app), "the key is still down from the menu");

    input(&mut app).set_key(KeyCode::Space, false);
    app.tick(FRAME);
    input(&mut app).set_key(KeyCode::Space, true);
    app.tick(FRAME);
    assert!(light(&mut app));
}

#[test]
fn a_visible_modal_menu_frees_and_then_restores_a_headless_lock() {
    let mut app = app();
    app.world
        .resource_or_default::<Cursor>()
        .set_mode(CursorMode::Locked, true);
    app.tick(FRAME);

    let cursor = app.world.get_resource::<Cursor>().unwrap();
    assert_eq!(cursor.mode(), CursorMode::Locked);
    assert_eq!(cursor.state(), CursorState::Free);

    show_menu(&mut app, false);
    assert_eq!(
        app.world.get_resource::<Cursor>().unwrap().state(),
        CursorState::Locked
    );
    show_menu(&mut app, true);
    assert_eq!(
        app.world.get_resource::<Cursor>().unwrap().state(),
        CursorState::Free
    );
}

#[test]
fn a_modal_menu_keeps_the_lock_when_free_in_menus_is_off() {
    let mut app = app();
    app.world
        .resource_or_default::<Cursor>()
        .set_mode(CursorMode::Locked, false);
    app.tick(FRAME);
    assert_eq!(
        app.world.get_resource::<Cursor>().unwrap().state(),
        CursorState::Locked
    );

    show_menu(&mut app, false);
    assert_eq!(
        app.world.get_resource::<Cursor>().unwrap().state(),
        CursorState::Locked
    );
    show_menu(&mut app, true);
    assert_eq!(
        app.world.get_resource::<Cursor>().unwrap().state(),
        CursorState::Locked
    );

    app.world
        .get_resource_mut::<Cursor>()
        .unwrap()
        .set_mode(CursorMode::Hidden, true);
    app.tick(FRAME);
    assert_eq!(
        app.world.get_resource::<Cursor>().unwrap().state(),
        CursorState::Hidden
    );
}

#[test]
fn a_menu_that_closes_requests_a_new_window_lock_once() {
    let mut app = app();
    show_menu(&mut app, false);
    let cursor = app.world.resource_or_default::<Cursor>();
    cursor.use_window_host();
    cursor.set_mode(CursorMode::Locked, true);
    assert!(cursor.take_lock_request());
    cursor.lock_started();

    show_menu(&mut app, true);
    let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
    assert_eq!(cursor.state(), CursorState::Free);
    assert!(!cursor.take_lock_request());

    show_menu(&mut app, false);
    let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
    assert_eq!(cursor.state(), CursorState::Pending);
    assert!(cursor.take_lock_request());
    assert!(!cursor.take_lock_request());
    cursor.lock_started();
    assert_eq!(cursor.state(), CursorState::Locked);
}

#[test]
fn the_top_drawn_modal_layer_keeps_the_focus_when_a_modal_bloom_layer_has_a_higher_order() {
    let mut app = app_with(vec![
        layer(LayerProps {
            order: 1,
            bloom: true,
            ..modal_layer(true)
        }),
        child(1, button(false)),
        child(2, bar(200.0, 20.0)),
        layer(modal_layer(true)),
        child(4, button(false)),
        child(5, bar(200.0, 20.0)),
    ]);
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(5));
}
