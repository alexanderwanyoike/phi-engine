//! The title scene, which starts the game, and its settings.

use phi_input::{GamepadButton, KeyCode};
use phi_script::QuitControl;
use phi_ui::UiViewport;

use crate::game::{Device, Game};

/// The time that a scene change and the start of the new scene take.
const SCENE_CHANGE: f32 = 0.1;

fn text_scale(game: &Game) -> f32 {
    game.app
        .world
        .get_resource::<UiViewport>()
        .unwrap()
        .text_scale
}

#[test]
fn the_title_shows_the_name_start_and_settings_and_no_quit_where_the_game_cannot_close() {
    let game = Game::from_title();
    let screen = game.screen();
    assert!(screen.shows("Lampwarden"), "{screen}");
    for label in ["Start", "Settings"] {
        assert!(game.button(label).is_some(), "no {label:?} in {screen}");
    }
    assert!(game.button("Quit").is_none(), "as on the web: {screen}");
}

#[test]
fn quit_on_the_title_closes_a_game_where_the_host_can_close_it() {
    let mut game = Game::from_title_with(|app| {
        app.insert_resource(QuitControl::allowed());
    });

    game.press("Quit", Device::Mouse);

    let quit = game.app.world.get_resource::<QuitControl>().unwrap();
    assert!(quit.is_requested());
}

#[test]
fn start_on_the_title_starts_the_first_night_with_each_device() {
    for device in [Device::Keyboard, Device::Mouse, Device::Gamepad] {
        let mut game = Game::from_title();

        game.press("Start", device);
        game.run(SCENE_CHANGE);

        assert!(game.is_playing_night(1), "{device:?}: {}", game.screen());
    }
}

#[test]
fn the_text_size_in_the_settings_stays_after_the_start_of_the_game() {
    let mut game = Game::from_title();
    game.press("Settings", Device::Keyboard);
    assert!(game.screen().shows("Text size"), "{}", game.screen());
    assert!(
        game.button("Start").is_none(),
        "the settings replace the title menu"
    );

    // The text size has the focus first, and right selects the next size.
    game.tap_key(KeyCode::Right);
    assert_eq!(text_scale(&game), 1.5);
    game.tap_gamepad(GamepadButton::DPadRight);
    assert_eq!(text_scale(&game), 2.0);

    game.press("Back", Device::Mouse);
    assert!(game.button("Start").is_some(), "{}", game.screen());
    game.press("Start", Device::Gamepad);
    game.run(SCENE_CHANGE);
    assert!(game.is_playing_night(1), "{}", game.screen());
    assert_eq!(text_scale(&game), 2.0);
}

#[test]
fn escape_closes_the_settings_of_the_title() {
    let mut game = Game::from_title();
    game.press("Settings", Device::Mouse);
    assert!(game.button("Back").is_some(), "{}", game.screen());

    game.tap_key(KeyCode::Escape);

    assert!(game.button("Start").is_some(), "{}", game.screen());
    assert!(game.button("Back").is_none(), "{}", game.screen());
}
