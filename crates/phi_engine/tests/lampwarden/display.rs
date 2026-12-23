//! The display page of the settings, and the prompt that asks the player to keep a new window.

use std::time::Duration;

use phi_core::{PauseReason, Time};
use phi_engine::ui::{ElementId, UiRect};
use phi_input::{GamepadButton, KeyCode};
use phi_render::{
    DisplayControl, DisplayMode, DisplayMonitor, DisplaySupport, MonitorLists, WindowMode,
};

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

/// The right arrow of a choice, which is at the end of its value part.
fn right_arrow(game: &Game, choice: ElementId) -> UiRect {
    let part = game.layout().part(choice).unwrap();
    let width = part.height / 2.0;
    UiRect::new(part.x + part.width - width, part.y, width, part.height)
}

/// Selects the option after the present one of the choice with this label.
fn select_next(game: &mut Game, label: &str, device: Device) {
    let choice = game.choice(label).unwrap();
    if device == Device::Mouse {
        game.click(right_arrow(game, choice));
        return;
    }
    game.focus(choice, device);
    match device {
        Device::Gamepad => game.tap_gamepad(GamepadButton::DPadRight),
        _ => game.tap_key(KeyCode::Right),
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

    assert!(
        game.button("Back").is_none(),
        "the prompt is in the place of the page: {}",
        game.screen()
    );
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

/// Starts at the display page of a computer with these monitors and modes.
fn display_page_with(lists: MonitorLists) -> Game {
    let mut game = Game::from_title_with(|app| {
        app.world
            .resource_or_default::<DisplayControl>()
            .show_monitors(lists);
    });
    game.press("Settings", Device::Keyboard);
    game.press("Display", Device::Keyboard);
    game
}

fn monitor(id: &str, width: u32, height: u32) -> DisplayMonitor {
    DisplayMonitor {
        id: id.to_owned(),
        width,
        height,
        primary: id == "HDMI-1",
    }
}

const FULL_HD: DisplayMode = DisplayMode {
    width: 1920,
    height: 1080,
    refresh_rate: 60,
};

const HD: DisplayMode = DisplayMode {
    width: 1280,
    height: 720,
    refresh_rate: 60,
};

#[test]
fn a_computer_with_one_monitor_and_no_modes_has_only_the_row_of_the_window() {
    let game = display_page_with(MonitorLists {
        monitors: vec![monitor("HDMI-1", 1920, 1080)],
        window_monitor: Some("HDMI-1".to_owned()),
        modes: Vec::new(),
    });

    assert_eq!(selected(&game, "Window"), "Windowed");
    for label in ["Monitor", "Resolution"] {
        assert!(game.choice(label).is_none(), "{label}: {}", game.screen());
    }
    assert!(game.button("Use this resolution").is_none());
}

#[test]
fn a_new_monitor_gets_its_own_resolutions_and_the_player_does_not_see_its_id() {
    let monitors = vec![monitor("HDMI-1", 1920, 1080), monitor("DP-2", 2560, 1440)];
    let on = |id: &str, modes: &[DisplayMode]| MonitorLists {
        monitors: monitors.clone(),
        window_monitor: Some(id.to_owned()),
        modes: modes.to_vec(),
    };
    let mut game = display_page_with(on("HDMI-1", &[FULL_HD, HD]));
    assert_eq!(selected(&game, "Monitor"), "Monitor 1 (1920 x 1080)");
    assert_eq!(selected(&game, "Resolution"), "1920 x 1080 at 60 Hz");

    select_next(&mut game, "Monitor", Device::Keyboard);
    assert_eq!(display(&game).current().monitor.as_deref(), Some("DP-2"));
    // The host moves the window, and then the system gives the modes of the other monitor.
    let control = game.app.world.resource_or_default::<DisplayControl>();
    control.show_monitors(on("DP-2", &[HD]));
    game.press("Keep", Device::Keyboard);

    assert_eq!(selected(&game, "Monitor"), "Monitor 2 (2560 x 1440)");
    assert_eq!(selected(&game, "Resolution"), "1280 x 720 at 60 Hz");
    assert!(!game.screen().shows("DP-2"), "{}", game.screen());
}

#[test]
fn a_resolution_starts_with_its_button_and_not_with_its_choice() {
    let folder = tempfile::tempdir().unwrap();
    let mut game = Game::from_title_in(folder.path());
    game.press("Settings", Device::Keyboard);
    game.press("Display", Device::Keyboard);
    // A game with no window starts with the mode 1920 x 1080 at 144 Hz, and then 60 Hz.
    select_next(&mut game, "Resolution", Device::Keyboard);
    select_next(&mut game, "Resolution", Device::Keyboard);
    assert!(!shows_prompt(&game), "{}", game.screen());
    assert_eq!(window_mode(&game), WindowMode::Windowed);

    game.press("Use this resolution", Device::Gamepad);
    game.press("Keep", Device::Gamepad);

    let mut game = restart(game, folder.path());
    assert_eq!(window_mode(&game), WindowMode::Fullscreen);
    assert_eq!(display(&game).current().fullscreen_mode, Some(HD));
    game.press("Settings", Device::Keyboard);
    game.press("Display", Device::Keyboard);
    assert_eq!(selected(&game, "Resolution"), "1280 x 720 at 60 Hz");
}

/// Starts at the settings of the title in a page that permits these window modes.
fn settings_in_a_page(window_modes: &[WindowMode]) -> Game {
    let support = DisplaySupport {
        window_modes: window_modes.to_vec(),
        modes: false,
        sizes: false,
        monitors: false,
        vsync: false,
        frame_limit: false,
    };
    let mut game = Game::from_title_with(|app| {
        app.world
            .resource_or_default::<DisplayControl>()
            .use_page_host(support);
    });
    game.press("Settings", Device::Keyboard);
    game
}

#[test]
fn a_page_with_no_fullscreen_has_no_display_page() {
    let game = settings_in_a_page(&[WindowMode::Windowed]);

    assert!(game.button("Back").is_some(), "{}", game.screen());
    assert!(game.button("Display").is_none(), "{}", game.screen());
}

/// The press of a gamepad does not start fullscreen in a browser.
#[test]
fn the_prompt_asks_for_a_click_or_a_key_while_the_browser_waits_for_it() {
    const HINT: &str = "Click or press a key to start fullscreen";
    let mut game = settings_in_a_page(&[WindowMode::Windowed, WindowMode::Fullscreen]);
    game.press("Display", Device::Gamepad);
    select_next(&mut game, "Window", Device::Gamepad);
    let screen = game.screen();
    assert!(screen.shows(HINT), "{screen}");
    assert!(!screen.shows("Keep these settings?"), "{screen}");

    let control = game.app.world.resource_or_default::<DisplayControl>();
    control.follow_page(true);
    game.run(FRAME);
    let screen = game.screen();
    assert!(screen.shows("Keep these settings?"), "{screen}");
    assert!(!screen.shows(HINT), "{screen}");

    // Escape in the browser leaves fullscreen, which is a revert.
    let control = game.app.world.resource_or_default::<DisplayControl>();
    control.follow_page(false);
    game.run(FRAME);
    assert!(!shows_prompt(&game), "{}", game.screen());
    assert_eq!(selected(&game, "Window"), "Windowed");
}

/// A virtual screen and some remote desktops give no refresh rate.
#[test]
fn a_mode_with_no_known_refresh_rate_shows_only_its_size() {
    let game = display_page_with(MonitorLists {
        monitors: vec![monitor("HDMI-1", 1280, 720)],
        window_monitor: Some("HDMI-1".to_owned()),
        modes: vec![DisplayMode {
            refresh_rate: 0,
            ..HD
        }],
    });

    assert_eq!(selected(&game, "Resolution"), "1280 x 720");
}

/// A way to end the wait for a click, with its name.
type NoStart = (&'static str, fn(&mut Game));

#[test]
fn the_window_row_shows_windowed_after_a_fullscreen_that_did_not_start() {
    let ends: [NoStart; 3] = [
        ("revert", |game| game.press("Revert", Device::Gamepad)),
        ("no answer", |game| {
            let control = game.app.world.resource_or_default::<DisplayControl>();
            control.advance(Duration::from_secs(15));
            game.run(FRAME);
        }),
        ("a refusal of the browser", |game| {
            let control = game.app.world.resource_or_default::<DisplayControl>();
            control.mode_refused();
            game.run(FRAME);
        }),
    ];
    for (name, end) in ends {
        let mut game = settings_in_a_page(&[WindowMode::Windowed, WindowMode::Fullscreen]);
        game.press("Display", Device::Gamepad);
        select_next(&mut game, "Window", Device::Gamepad);
        assert!(shows_prompt(&game), "{name}: {}", game.screen());

        end(&mut game);

        assert!(!shows_prompt(&game), "{name}: {}", game.screen());
        assert_eq!(selected(&game, "Window"), "Windowed", "{name}");
    }
}

#[test]
fn the_display_page_forgets_a_resolution_that_the_player_did_not_use() {
    let mut game = Game::from_title();
    game.press("Settings", Device::Keyboard);
    game.press("Display", Device::Keyboard);
    let first = selected(&game, "Resolution");
    select_next(&mut game, "Resolution", Device::Keyboard);
    assert_ne!(selected(&game, "Resolution"), first);

    game.press("Back", Device::Keyboard);
    game.press("Display", Device::Keyboard);

    assert_eq!(selected(&game, "Resolution"), first);
}

/// Else the window changes some seconds later, while the player plays.
#[test]
fn a_tool_that_resumes_the_game_during_the_prompt_brings_the_old_window_back() {
    let mut game = Game::start_without_glooms();
    game.tap_key(KeyCode::Escape);
    game.press("Settings", Device::Keyboard);
    select_borderless(&mut game, Device::Keyboard);

    let time = game.app.world.get_resource_mut::<Time>().unwrap();
    time.resume();
    game.run(FRAME);

    assert!(!shows_prompt(&game), "{}", game.screen());
    assert_eq!(window_mode(&game), WindowMode::Windowed);
}

/// The system can open the window on a monitor that is not the primary one.
#[test]
fn the_monitor_row_shows_the_monitor_of_the_window_when_the_player_selected_none() {
    let monitors = vec![monitor("HDMI-1", 1920, 1080), monitor("DP-2", 2560, 1440)];
    let on = |id: &str| MonitorLists {
        monitors: monitors.clone(),
        window_monitor: Some(id.to_owned()),
        modes: Vec::new(),
    };
    let mut game = display_page_with(on("DP-2"));
    assert_eq!(selected(&game, "Monitor"), "Monitor 2 (2560 x 1440)");
    assert_eq!(display(&game).current().monitor, None);

    // The system moves the window to the other monitor, with the menu open.
    let control = game.app.world.resource_or_default::<DisplayControl>();
    control.show_monitors(on("HDMI-1"));
    game.run(0.1);
    assert_eq!(selected(&game, "Monitor"), "Monitor 1 (1920 x 1080)");

    select_next(&mut game, "Monitor", Device::Keyboard);
    assert!(shows_prompt(&game), "{}", game.screen());
    let monitor = display(&game).current().monitor.clone();
    assert_eq!(monitor.as_deref(), Some("DP-2"));
}
