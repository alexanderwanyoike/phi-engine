//! The music and the effects of Lampwarden, on the buses of its `phi.toml`.

use phi_audio::{AudioMixer, SoundId};
use phi_engine::asset::AssetServer;
use phi_input::KeyCode;

use crate::game::{Device, Game, SCENE_CHANGE};

const MUSIC: &str = "assets/music/cool-adventure.ogg";

/// The path, the bus and the loop flag of each sound in the mixer, with its ID.
fn sounds(game: &Game) -> Vec<(SoundId, String, Option<String>, bool)> {
    let mixer = game.app.world.get_resource::<AudioMixer>().unwrap();
    let server = game.app.world.get_resource::<AssetServer>().unwrap();
    mixer
        .sounds()
        .map(|sound| {
            let path = server
                .path(sound.sound)
                .map_or_else(String::new, ToString::to_string);
            let bus = sound.bus.map(|bus| bus.as_str().to_owned());
            (sound.id, path, bus, sound.looped)
        })
        .collect()
}

/// The ID of the one music loop on the music bus. Fails if there is no loop or more than one.
fn music_loop(game: &Game, at: &str) -> SoundId {
    let loops: Vec<_> = sounds(game)
        .into_iter()
        .filter(|(_, _, bus, _)| bus.as_deref() == Some("music"))
        .collect();
    match loops.as_slice() {
        [(id, path, _, true)] if path == MUSIC => *id,
        _ => panic!("{at}: not one loop of {MUSIC} on the music bus: {loops:?}"),
    }
}

#[test]
fn the_title_the_courtyard_and_the_title_again_keep_one_music_loop_on_the_music_bus() {
    let mut game = Game::from_title();
    let first = music_loop(&game, "the title");

    game.press("Start", Device::Keyboard);
    game.run(SCENE_CHANGE);
    assert!(game.is_playing_night(1), "{}", game.screen());
    assert_eq!(music_loop(&game, "the courtyard"), first);

    game.tap_key(KeyCode::Escape);
    game.press("Title", Device::Keyboard);
    game.run(SCENE_CHANGE);
    assert!(game.button("Start").is_some(), "{}", game.screen());
    assert_eq!(music_loop(&game, "the title again"), first);
}
