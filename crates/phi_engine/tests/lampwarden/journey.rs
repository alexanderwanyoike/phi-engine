//! A player plays all of Lampwarden from the title, with the keyboard, the mouse and a gamepad.

use phi_core::PauseReason;
use phi_input::{GamepadButton, KeyCode};

use crate::game::{Device, Game, FRAME, SCENE_CHANGE};

const WON: &str = "You kept the light";
const LOST: &str = "went out";

#[test]
fn a_player_goes_from_the_title_through_a_pause_a_win_and_a_loss_and_back_to_the_title() {
    let mut game = Game::from_entry_scene();
    assert!(game.button("Start").is_some(), "{}", game.screen());

    game.press("Start", Device::Keyboard);
    game.run(SCENE_CHANGE);
    assert!(game.is_playing_night(1), "{}", game.screen());

    game.tap_gamepad(GamepadButton::Start);
    assert_eq!(game.pause_reason(), Some(PauseReason::Game));
    assert!(game.message().contains("Paused"), "{}", game.message());
    game.press("Settings", Device::Mouse);
    game.tap_gamepad(GamepadButton::DPadRight);
    assert_eq!(game.text_scale(), 1.5);
    game.press("Back", Device::Gamepad);
    game.press("Resume", Device::Keyboard);
    game.run(FRAME);
    assert_eq!(game.pause_reason(), None);
    assert!(game.is_playing_night(1), "{}", game.screen());

    let mut is_refilling = false;
    for _ in 0..60 * 420 {
        if game.message().contains("Dawn") {
            game.continue_with("Next night", Device::Keyboard);
        }
        game.play_a_frame(&mut is_refilling);
        assert!(!game.message().contains(LOST), "the player lost");
        if game.message().contains(WON) {
            break;
        }
    }
    assert!(game.message().contains(WON), "{}", game.message());
    game.continue_with("Play again", Device::Mouse);
    assert!(game.is_playing_night(1), "{}", game.screen());

    game.walk_to("Lamp1", 3.0);
    for _ in 0..60 * 60 {
        game.run(FRAME);
        if game.message().contains(LOST) {
            break;
        }
    }
    assert!(game.message().contains(LOST), "{}", game.message());
    game.continue_with("Play again", Device::Gamepad);
    assert!(game.is_playing_night(1), "{}", game.screen());

    game.tap_key(KeyCode::Escape);
    game.press("Title", Device::Mouse);
    game.run(SCENE_CHANGE);
    assert_eq!(game.pause_reason(), None);
    assert!(game.button("Start").is_some(), "{}", game.screen());
}
