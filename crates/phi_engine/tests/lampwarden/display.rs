//! The display page of the settings, and the prompt that asks the player to keep a new window.

use phi_core::PauseReason;
use phi_input::{GamepadButton, KeyCode};
use phi_render::{DisplayControl, WindowMode};

use crate::game::{Device, Game, FRAME};
use crate::settings::{restart, OPENS};

const DEVICES: [Device; 3] = [Device::Keyboard, Device::Mouse, Device::Gamepad];

fn display(game: &Game) -> &DisplayControl {
    game.app.world.get_resource::<DisplayControl>().unwrap()
}

fn window_mode(game: &Game) -> WindowMode {
    display(game).current().settings.window_mode
}

/// The option that the choice with this label shows.
fn selected(game: &Game, label: &str) -> String {
    let choice = game.choice(label);
    let choice = choice.unwrap_or_else(|| panic!("no {label:?} in {}", game.screen()));
    game.selected_option(choice).to_owned()
}

fn shows_prompt(game: &Game) -> bool {
    game.button("Keep").is_some()
}

/// Selects the option after the present one of the choice with this label.
fn select_next(game: &mut Game, label: &str, device: Device) {
    let choice = game.choice(label).unwrap();
    if device == Device::Gamepad {
        game.focus(choice, device);
        game.tap_gamepad(GamepadButton::DPadRight);
    } else {
        game.focus(choice, Device::Keyboard);
        game.tap_key(KeyCode::Right);
    }
}

/// Selects a borderless window in the display page, which shows the prompt.
fn select_borderless(game: &mut Game, device: Device) {
    game.press("Display", device);
    assert_eq!(selected(game, "Window"), "Windowed");
    select_next(game, "Window", device);
    assert_eq!(window_mode(game), WindowMode::Borderless);
    let screen = game.screen();
    assert!(screen.shows("Keep these settings?"), "{screen}");
    assert!(screen.shows("Revert in 15 s"), "{screen}");
}

#[test]
fn a_window_that_the_player_keeps_is_there_at_the_next_start() {
    for (menu, open) in OPENS {
        for device in DEVICES {
            let folder = tempfile::tempdir().unwrap();
            let mut game = Game::from_title_in(folder.path());
            open(&mut game);
            select_borderless(&mut game, device);

            game.press("Keep", device);

            assert!(!shows_prompt(&game), "{menu}, {device:?}");
            assert_eq!(selected(&game, "Window"), "Borderless");
            // Keep saves, so a player who closes the game now keeps the window too.
            let mut game = restart(game, folder.path());
            assert_eq!(window_mode(&game), WindowMode::Borderless, "{menu}");
            game.press("Settings", device);
            game.press("Display", device);
            assert_eq!(selected(&game, "Window"), "Borderless");
        }
    }
}

/// A way to answer the prompt with the old window, with its name.
type End = (&'static str, fn(&mut Game));

#[test]
fn revert_escape_and_no_answer_bring_the_old_window_back_and_the_display_page_stays() {
    let ends: [End; 6] = [
        ("the mouse", |game| game.press("Revert", Device::Mouse)),
        ("the keyboard", |game| {
            game.press("Revert", Device::Keyboard);
        }),
        ("the gamepad", |game| game.press("Revert", Device::Gamepad)),
        ("escape", |game| game.tap_key(KeyCode::Escape)),
        ("the east button", |game| {
            game.tap_gamepad(GamepadButton::East);
        }),
        ("no answer", |game| game.run(15.0 + FRAME)),
    ];
    for (menu, open) in OPENS {
        for (name, end) in ends {
            let at = format!("{name} in {menu}");
            let folder = tempfile::tempdir().unwrap();
            let mut game = Game::from_title_in(folder.path());
            open(&mut game);
            let pause = game.pause_reason();
            select_borderless(&mut game, Device::Keyboard);

            end(&mut game);

            assert!(!shows_prompt(&game), "{at}");
            assert_eq!(window_mode(&game), WindowMode::Windowed, "{at}");
            assert_eq!(selected(&game, "Window"), "Windowed", "{at}");
            assert_eq!(game.pause_reason(), pause, "{at}");
            game.press("Back", Device::Keyboard);
            game.press("Back", Device::Keyboard);
            let game = restart(game, folder.path());
            assert_eq!(window_mode(&game), WindowMode::Windowed, "{at}");
        }
    }
}

/// A save before the answer writes the old window, so Back must wait for the answer.
#[test]
fn the_player_answers_the_prompt_before_back() {
    let mut game = Game::from_title();
    game.press("Settings", Device::Keyboard);
    game.press("Display", Device::Keyboard);
    select_next(&mut game, "Window", Device::Keyboard);

    let answers = [game.button("Keep"), game.button("Revert")];
    for key in [KeyCode::Down, KeyCode::Down, KeyCode::Up, KeyCode::Up] {
        game.tap_key(key);
        assert!(answers.contains(&game.focused()), "{key:?}");
    }
    assert!(shows_prompt(&game), "{}", game.screen());
}

#[test]
fn escape_goes_back_one_page_at_a_time() {
    let mut game = Game::start_without_glooms();
    game.tap_key(KeyCode::Escape);
    game.press("Settings", Device::Keyboard);
    game.press("Display", Device::Keyboard);

    game.tap_key(KeyCode::Escape);
    assert!(game.choice("Text size").is_some(), "{}", game.screen());
    game.tap_key(KeyCode::Escape);
    assert!(game.button("Resume").is_some(), "{}", game.screen());
    assert_eq!(game.pause_reason(), Some(PauseReason::Game));
}
