//! The settings of the player, which stay after the game closes.

use std::path::Path;

use phi_engine::storage::Storage;
use phi_input::KeyCode;

use crate::audio::{assert_near, bus};
use crate::game::{Device, Game, SCENE_CHANGE};

/// A way to open the settings from the title scene, with its name.
type Open = (&'static str, fn(&mut Game));

const OPENS: [Open; 2] = [
    ("the title", |game| game.press("Settings", Device::Keyboard)),
    ("the pause menu", |game| {
        game.press("Start", Device::Keyboard);
        game.run(SCENE_CHANGE);
        game.tap_key(KeyCode::Escape);
        game.press("Settings", Device::Keyboard);
    }),
];

/// Closes the game after its files are on the disk, and starts it again.
fn restart(mut game: Game, folder: &Path) -> Game {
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
