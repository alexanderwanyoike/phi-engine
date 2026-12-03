//! A player plays all of Lampwarden from the title, with the keyboard, the mouse and a gamepad.

use phi_core::{PauseReason, Time};
use phi_input::{GamepadButton, KeyCode};
use phi_ui::UiViewport;

use crate::game::{Device, Game, FRAME};

/// The time that a scene change and the start of the new scene take.
const SCENE_CHANGE: f32 = 0.1;
const WON: &str = "You kept the light";
const LOST: &str = "went out";

fn is_paused(game: &Game) -> bool {
    game.app.world.get_resource::<Time>().unwrap().paused == Some(PauseReason::Game)
}

/// Stops the warden, and presses a button of a result screen.
fn choose(game: &mut Game, button: &str, device: Device) {
    game.walk(0.0, 0.0);
    game.hold("light", false);
    game.hold("sprint", false);
    game.press(button, device);
    game.run(FRAME);
}

#[test]
fn a_player_goes_from_the_title_through_a_pause_a_win_and_a_loss_and_back_to_the_title() {
    let mut game = Game::from_entry_scene();
    assert!(game.button("Start").is_some(), "{}", game.screen());

    game.press("Start", Device::Keyboard);
    game.run(SCENE_CHANGE);
    assert!(game.is_playing_night(1), "{}", game.screen());

    game.tap_gamepad(GamepadButton::Start);
    assert!(is_paused(&game));
    assert!(game.message().contains("Paused"), "{}", game.message());
    game.press("Settings", Device::Mouse);
    game.tap_gamepad(GamepadButton::DPadRight);
    let text_scale = game
        .app
        .world
        .get_resource::<UiViewport>()
        .unwrap()
        .text_scale;
    assert_eq!(text_scale, 1.5);
    game.press("Back", Device::Gamepad);
    game.press("Resume", Device::Keyboard);
    game.run(FRAME);
    assert!(!is_paused(&game));
    assert!(game.is_playing_night(1), "{}", game.screen());

    let mut is_refilling = false;
    for _ in 0..60 * 420 {
        if game.message().contains("Dawn") {
            choose(&mut game, "Next night", Device::Keyboard);
        }
        game.play_a_frame(&mut is_refilling);
        assert!(!game.message().contains(LOST), "the player lost");
        if game.message().contains(WON) {
            break;
        }
    }
    assert!(game.message().contains(WON), "{}", game.message());
    choose(&mut game, "Play again", Device::Mouse);
    assert!(game.is_playing_night(1), "{}", game.screen());

    game.walk_to("Lamp1", 3.0);
    for _ in 0..60 * 60 {
        game.run(FRAME);
        if game.message().contains(LOST) {
            break;
        }
    }
    assert!(game.message().contains(LOST), "{}", game.message());
    choose(&mut game, "Play again", Device::Gamepad);
    assert!(game.is_playing_night(1), "{}", game.screen());

    game.tap_key(KeyCode::Escape);
    game.press("Title", Device::Mouse);
    game.run(SCENE_CHANGE);
    assert!(!is_paused(&game));
    assert!(game.button("Start").is_some(), "{}", game.screen());
}
