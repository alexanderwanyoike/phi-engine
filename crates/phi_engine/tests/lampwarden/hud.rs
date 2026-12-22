//! The HUD of the game scene, which tells the player what to do.

use phi_core::Vec2;
use phi_input::{GamepadButton, KeyCode};

use phi_engine::ui::FontPath;

use crate::game::{Game, FRAME};
use crate::support::styled_text;

#[test]
fn the_hud_shows_the_night_in_the_project_font() {
    let game = Game::start_without_glooms();
    let (night, _) = styled_text(&game.app, "Night 1").expect("the night text");
    assert_eq!(
        night.font,
        Some(FontPath::new("fonts/Bangers-Regular.ttf")),
        "{night:?}"
    );
}

#[test]
fn in_reach_of_a_dark_lamp_the_prompt_says_hold_space_and_its_bar_fills_while_the_player_holds() {
    let mut game = Game::start_without_glooms();
    assert!(game.prompt().texts.is_empty(), "{}", game.prompt());

    game.walk_to("Lamp2", 1.4);
    let prompt = game.prompt();
    assert_eq!(prompt.texts, ["Hold Space to light the lamp"], "{prompt}");
    assert_eq!(prompt.bars, [0.0], "{prompt}");

    game.hold("light", true);
    game.run(0.5);
    let fill = game.prompt().bars[0];
    assert!((0.3..0.7).contains(&fill), "{}", game.prompt());

    game.run(1.0);
    game.hold("light", false);
    game.run(FRAME);
    assert!(game.brightness("Lamp2") > 0.0);
    assert!(
        game.prompt().texts.is_empty(),
        "a lamp that just got its oil takes no more: {}",
        game.prompt()
    );
}

#[test]
fn the_prompt_says_fill_at_a_burning_lamp_that_can_take_more_oil() {
    let mut game = Game::start_without_glooms();
    game.light("Lamp2");
    // A lamp can take oil again when it has less than 90% of its time left.
    game.run(8.0);

    assert_eq!(game.prompt().texts, ["Hold Space to fill the lamp"]);
}

#[test]
fn the_prompt_names_the_button_of_the_device_that_the_player_used_last() {
    let mut game = Game::start_without_glooms();
    game.walk_to("Lamp2", 1.4);

    game.tap_gamepad(GamepadButton::East);
    assert_eq!(game.prompt().texts, ["Hold A to light the lamp"]);

    game.tap_key(KeyCode::Shift);
    assert_eq!(game.prompt().texts, ["Hold Space to light the lamp"]);
}

#[test]
fn the_control_help_names_the_controls_of_the_device_that_the_player_used_last() {
    let keyboard = [
        "Move: WASD or arrow keys",
        "Sprint: hold Shift",
        "Light a lamp: hold Space",
        "Pause: Esc",
    ];
    let gamepad = [
        "Move: left stick",
        "Sprint: hold B",
        "Light a lamp: hold A",
        "Pause: Start",
    ];
    let shows_all = |game: &Game, parts: &[&str]| {
        let help = game.control_help();
        parts.iter().all(|part| help.shows(part))
    };
    let mut game = Game::start_without_glooms();
    // The help hides in the first frame, because the game waits for its preloads.
    game.run(FRAME);
    assert!(shows_all(&game, &keyboard), "{}", game.control_help());

    game.tap_gamepad(GamepadButton::DPadUp);
    assert!(shows_all(&game, &gamepad), "{}", game.control_help());

    // The mouse cannot move the warden, so the help names the keys.
    game.input().set_mouse_ndc(Vec2::new(0.5, 0.5));
    game.run(FRAME);
    assert!(shows_all(&game, &keyboard), "{}", game.control_help());
}

#[test]
fn the_control_help_and_the_prompt_hide_while_a_menu_is_on_the_screen() {
    let mut game = Game::start_without_glooms();
    game.walk_to("Lamp2", 1.4);
    assert!(!game.prompt().texts.is_empty(), "{}", game.prompt());

    game.tap_key(KeyCode::Escape);
    assert!(
        game.control_help().texts.is_empty(),
        "{}",
        game.control_help()
    );
    assert!(game.prompt().texts.is_empty(), "{}", game.prompt());

    game.tap_key(KeyCode::Escape);
    game.run(FRAME);
    assert!(!game.control_help().texts.is_empty(), "after the pause");
    assert!(!game.prompt().texts.is_empty(), "after the pause");

    game.hold("light", true);
    game.run(45.0);
    assert!(game.message().contains("went out"), "{}", game.message());
    assert!(
        game.control_help().texts.is_empty(),
        "{}",
        game.control_help()
    );
}
