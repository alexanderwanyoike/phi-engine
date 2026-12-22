//! The music and the effects of Lampwarden, on the buses of its `phi.toml`.

use std::collections::BTreeSet;

use phi_audio::{AudioMixer, SoundId};
use phi_core::{Stage, World};
use phi_engine::asset::AssetServer;
use phi_input::KeyCode;

use crate::game::{Device, Game, FRAME, SCENE_CHANGE};
use crate::project::set_property;

const MUSIC: &str = "assets/music/cool-adventure.ogg";

/// The path, the bus and the loop flag of each sound in the mixer, with its ID.
fn sounds(world: &World) -> Vec<(SoundId, String, Option<String>, bool)> {
    let mixer = world.get_resource::<AudioMixer>().unwrap();
    let server = world.get_resource::<AssetServer>().unwrap();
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
    let loops: Vec<_> = sounds(&game.app.world)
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

/// The path and the bus of each sound that played.
#[derive(Default)]
struct Played(BTreeSet<(String, Option<String>)>);

/// With no device, a one-shot ends when the mixer advances in `PostUpdate`. This system runs in
/// `Update`, after the scripts, so it sees each one-shot of the frame.
fn record_played(world: &mut World) {
    let sounds = sounds(world);
    let played = world.resource_or_default::<Played>();
    for (_, path, bus, _) in sounds {
        played.0.insert((path, bus));
    }
}

/// Plays the game with `play`, and gives the sounds that played.
fn played_sounds(
    mut game: Game,
    play: impl FnOnce(&mut Game),
) -> BTreeSet<(String, Option<String>)> {
    game.app.add_system(Stage::Update, record_played);
    play(&mut game);
    game.app.world.resource_or_default::<Played>().0.clone()
}

#[test]
fn each_effect_of_a_night_plays_on_the_effects_bus() {
    let short_burn = Game::start_with(|app| {
        set_property(app, "Night", "glooms", 0.into());
        set_property(app, "Night", "extraGloomsEachNight", 0.into());
        set_property(app, "Night", "burnSeconds", 5.into());
    });
    let mut played = played_sounds(short_burn, |game| {
        game.light("Lamp2");
        game.walk_to("Hearth", 2.0);
        game.run(6.0);
    });
    played.extend(played_sounds(Game::start_without_glooms(), |game| {
        game.light_every_lamp();
        assert!(game.message().contains("Dawn"), "{}", game.message());
    }));
    played.extend(played_sounds(Game::start(), |game| {
        game.walk_to("Lamp1", 3.0);
        for _ in 0..60 * 60 {
            game.run(FRAME);
            if game.message().contains("went out") {
                break;
            }
        }
        assert!(game.message().contains("went out"), "{}", game.message());
    }));

    let effects: Vec<_> = played
        .into_iter()
        .filter(|(path, _)| path != MUSIC)
        .collect();
    let on_effects = |path: &str| (path.to_owned(), Some("effects".to_owned()));
    assert_eq!(
        effects,
        [
            on_effects("assets/sounds/dash.wav"),
            on_effects("assets/sounds/explosion.wav"),
            on_effects("assets/sounds/hit.wav"),
            on_effects("assets/sounds/level_up.wav"),
            on_effects("assets/sounds/pickup.wav"),
        ]
    );
}
