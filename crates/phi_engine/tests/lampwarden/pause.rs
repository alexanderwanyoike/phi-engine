//! The pause menu of the game scene.

use phi_core::{PauseReason, Time};
use phi_input::{GamepadButton, KeyCode};
use phi_ui::UiViewport;

use crate::game::{Device, Game, FRAME};

const PAUSE_MENU: [&str; 4] = ["Resume", "Settings", "Restart", "Title"];

fn pause_reason(game: &Game) -> Option<PauseReason> {
    game.app.world.get_resource::<Time>().unwrap().paused
}

/// Starts a night with no Glooms, and pauses it with Escape.
fn paused_game() -> Game {
    let mut game = Game::start_without_glooms();
    game.tap_key(KeyCode::Escape);
    assert_eq!(pause_reason(&game), Some(PauseReason::Game));
    game
}

#[test]
fn escape_pauses_the_game_and_shows_the_pause_menu() {
    let game = paused_game();

    assert!(game.message().contains("Paused"), "{}", game.message());
    for label in PAUSE_MENU {
        assert!(
            game.button(label).is_some(),
            "no {label:?}: {}",
            game.screen()
        );
    }
}

#[test]
fn the_warden_does_not_move_in_the_pause() {
    let mut game = paused_game();
    let start = game.position("Warden");

    game.walk(1.0, 0.0);
    game.run(1.0);

    assert_eq!(game.position("Warden"), start);
}

#[test]
fn resume_escape_and_the_start_button_resume_the_game() {
    let resumes: [fn(&mut Game); 3] = [
        |game| game.press("Resume", Device::Mouse),
        |game| game.tap_key(KeyCode::Escape),
        |game| game.tap_gamepad(GamepadButton::Start),
    ];
    for (index, resume) in resumes.into_iter().enumerate() {
        let mut game = paused_game();

        resume(&mut game);
        game.run(FRAME);

        assert_eq!(pause_reason(&game), None, "resume {index}");
        assert!(
            game.is_playing_night(1),
            "resume {index}: {}",
            game.screen()
        );
        let start = game.position("Warden");
        game.walk(1.0, 0.0);
        game.run(0.5);
        assert!(game.position("Warden").x > start.x + 1.0, "resume {index}");
    }
}

#[test]
fn the_settings_of_the_pause_menu_change_the_text_size_and_escape_goes_back() {
    let mut game = paused_game();

    game.press("Settings", Device::Keyboard);
    assert!(game.screen().shows("Text size"), "{}", game.screen());
    game.tap_key(KeyCode::Right);
    let text_scale = game
        .app
        .world
        .get_resource::<UiViewport>()
        .unwrap()
        .text_scale;
    assert_eq!(text_scale, 1.5);

    game.tap_key(KeyCode::Escape);
    assert!(game.button("Resume").is_some(), "{}", game.screen());
    assert_eq!(
        pause_reason(&game),
        Some(PauseReason::Game),
        "back is not resume"
    );

    game.press("Resume", Device::Gamepad);
    game.run(FRAME);
    assert_eq!(pause_reason(&game), None);
}

#[test]
fn restart_starts_the_night_again() {
    let mut game = Game::start_without_glooms();
    let start = game.position("Warden");
    game.light("Lamp2");
    game.walk_to("Lamp1", 3.0);
    game.tap_key(KeyCode::Escape);

    game.press("Restart", Device::Gamepad);
    game.run(FRAME);

    assert_eq!(pause_reason(&game), None);
    assert!(game.is_playing_night(1), "{}", game.screen());
    assert_eq!(game.brightness("Lamp2"), 0.0, "a lamp still burns");
    assert!(game.position("Warden").distance(start) < 0.1);
    assert!(game.oil() > 0.99);
}

#[test]
fn title_in_the_pause_menu_ends_the_pause_and_goes_to_the_title_scene() {
    let mut game = paused_game();

    game.press("Title", Device::Keyboard);
    game.run(0.1);

    assert_eq!(pause_reason(&game), None);
    assert!(game.button("Start").is_some(), "{}", game.screen());
}

#[test]
fn the_space_press_that_selects_resume_does_not_light_the_lamp_in_reach() {
    let mut game = Game::start_without_glooms();
    game.walk_to("Lamp2", 1.4);
    assert!(!game.prompt().texts.is_empty(), "the lamp is in reach");
    game.tap_key(KeyCode::Escape);

    // Space is also the accept key, and Resume has the focus first.
    game.input().set_key(KeyCode::Space, true);
    game.run(1.5);

    assert_eq!(pause_reason(&game), None);
    assert_eq!(game.brightness("Lamp2"), 0.0, "the press lit the lamp");
    game.input().set_key(KeyCode::Space, false);
}

#[test]
fn a_pause_for_the_focus_shows_no_pause_menu() {
    let mut game = Game::start_without_glooms();

    // The window host does this when the window loses the focus.
    game.app.world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Focus);
    game.run(0.2);

    assert!(game.button("Resume").is_none(), "{}", game.screen());
    assert_eq!(pause_reason(&game), Some(PauseReason::Focus));
}
