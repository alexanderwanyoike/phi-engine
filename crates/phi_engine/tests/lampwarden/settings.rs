//! The settings of the player, which stay after the game closes.

use std::fs;
use std::path::{Path, PathBuf};

use phi_engine::storage::Storage;
use phi_input::KeyCode;
use phi_ui::UiViewport;

use crate::audio::{assert_near, bus, set_bus};
use crate::game::{Device, Game, FRAME, SCENE_CHANGE};

/// A way to open the settings from the title scene, with its name.
pub type Open = (&'static str, fn(&mut Game));

pub const OPENS: [Open; 2] = [
    ("the title", |game| game.press("Settings", Device::Keyboard)),
    ("the pause menu", |game| {
        game.press("Start", Device::Keyboard);
        game.run(SCENE_CHANGE);
        game.tap_key(KeyCode::Escape);
        game.press("Settings", Device::Keyboard);
    }),
];

/// Closes the game after its files are on the disk, and starts it again.
pub fn restart(mut game: Game, folder: &Path) -> Game {
    let storage = game.app.world.get_resource_mut::<Storage>().unwrap();
    storage.finish();
    drop(game);
    Game::from_title_in(folder)
}

#[test]
fn the_text_size_and_the_volumes_stay_after_a_restart() {
    let closes: [fn(&mut Game); 2] = [
        |game| game.press("Back", Device::Mouse),
        |game| game.tap_key(KeyCode::Escape),
    ];
    for ((menu, open), close) in OPENS.into_iter().zip(closes) {
        let folder = tempfile::tempdir().unwrap();
        let mut game = Game::from_title_in(folder.path());
        open(&mut game);
        game.tap_key(KeyCode::Right);
        game.focus(game.slider("Music").unwrap(), Device::Keyboard);
        for _ in 0..6 {
            game.tap_key(KeyCode::Left);
        }
        game.focus(game.slider("Effects").unwrap(), Device::Keyboard);
        game.tap_key(KeyCode::Left);
        close(&mut game);

        let mut game = restart(game, folder.path());
        assert_eq!(game.text_scale(), 1.5, "{menu}");
        assert_near(bus(&game, "music"), 0.4, menu);
        assert_near(bus(&game, "effects"), 0.9, menu);
        game.press("Settings", Device::Keyboard);
        let text_size = game.choice("Text size").unwrap();
        assert_eq!(game.selected_option(text_size), "150%", "{menu}");
        assert_eq!(game.slider_value(game.slider("Music").unwrap()), 40.0);
        assert_eq!(game.slider_value(game.slider("Effects").unwrap()), 90.0);
    }
}

/// Sets the text scale as a tool does.
fn set_text_scale(game: &mut Game, scale: f32) {
    let viewport = game.app.world.get_resource_mut::<UiViewport>().unwrap();
    viewport.set_text_scale(scale).unwrap();
}

#[test]
fn the_settings_show_the_nearest_option_of_a_value_from_a_tool_and_do_not_change_it() {
    let folder = tempfile::tempdir().unwrap();
    let mut game = Game::from_title_in(folder.path());
    // The menu reads the values each time that it opens, so the second time has new values.
    for (scale, option) in [(1.9, "200%"), (1.4, "150%")] {
        set_text_scale(&mut game, scale);
        set_bus(&mut game, "music", 0.45);
        set_bus(&mut game, "effects", 1.2);

        game.press("Settings", Device::Keyboard);
        let text_size = game.choice("Text size").unwrap();
        assert_eq!(game.selected_option(text_size), option);
        assert_eq!(game.slider_value(game.slider("Music").unwrap()), 45.0);
        assert_eq!(game.slider_value(game.slider("Effects").unwrap()), 100.0);
        game.press("Back", Device::Keyboard);
    }

    let game = restart(game, folder.path());
    assert_near(game.text_scale(), 1.4, "the text scale");
    assert_near(bus(&game, "music"), 0.45, "music");
    assert_near(bus(&game, "effects"), 1.2, "effects");
}

/// Waits until the save is on the disk or failed, and gives the scripts the result.
pub fn finish_save(game: &mut Game) {
    let storage = game.app.world.get_resource_mut::<Storage>().unwrap();
    storage.finish();
    game.run(FRAME);
}

/// Puts a folder at the path of the settings file, which stops each write of the settings.
pub fn block_saves(folder: &Path) -> PathBuf {
    let blocker = folder.join("settings.toml");
    fs::create_dir(&blocker).unwrap();
    blocker
}

pub const NOTICE: &str = "Phi could not save the settings";

#[test]
fn a_save_that_fails_shows_a_notice_until_the_player_opens_the_settings_or_a_save_works() {
    for (menu, open) in OPENS {
        let folder = tempfile::tempdir().unwrap();
        let mut game = Game::from_title_in(folder.path());
        let blocker = block_saves(folder.path());
        open(&mut game);
        game.press("Back", Device::Keyboard);
        finish_save(&mut game);
        assert!(game.screen().shows(NOTICE), "{menu}: {}", game.screen());

        game.press("Settings", Device::Keyboard);
        assert!(!game.screen().shows(NOTICE), "{menu}: {}", game.screen());

        fs::remove_dir(&blocker).unwrap();
        game.press("Back", Device::Keyboard);
        finish_save(&mut game);
        assert!(game.button("Settings").is_some(), "{}", game.screen());
        assert!(!game.screen().shows(NOTICE), "{menu}: {}", game.screen());
    }
}
