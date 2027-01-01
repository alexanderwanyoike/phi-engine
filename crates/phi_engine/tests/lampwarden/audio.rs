//! The music and the effects of Lampwarden, on the buses of its `phi.toml`.

use std::collections::BTreeSet;

use phi_audio::{
    apply_audio_command, AudioCommand, AudioMixer, BusName, FadeSeconds, SetBusArgs, SoundId,
    Volume,
};
use phi_core::{PauseReason, Stage, World};
use phi_engine::asset::AssetServer;
use phi_input::{GamepadButton, KeyCode};

use crate::game::{Device, Game, FRAME, SCENE_CHANGE};
use crate::project::set_property;

const MUSIC: &str = "assets/music/cool-adventure.ogg";
/// The volume of the music track while the pause menu is open.
const PAUSED_MUSIC: f32 = 0.3;
/// The time of the fades of the pause menu.
const PAUSE_FADE: f32 = 0.4;
/// The fade-in of the music is 2 s, with a margin of 0.1 s so that the fade is complete.
const FADE_IN: f32 = 2.1;

/// A sound in the mixer.
#[derive(Debug)]
pub struct MixedSound {
    pub id: SoundId,
    pub path: String,
    bus: Option<String>,
    looped: bool,
}

/// The file of a sound that played, and its bus.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct PlayedFile {
    path: String,
    bus: Option<String>,
}

/// Each sound in the mixer, in ID order.
pub fn sounds(world: &World) -> Vec<MixedSound> {
    let mixer = world.get_resource::<AudioMixer>().unwrap();
    let server = world.get_resource::<AssetServer>().unwrap();
    mixer
        .sounds()
        .map(|sound| {
            let path = server
                .path(sound.sound)
                .map_or_else(String::new, ToString::to_string);
            MixedSound {
                id: sound.id,
                path,
                bus: sound.bus.map(|bus| bus.as_str().to_owned()),
                looped: sound.looped,
            }
        })
        .collect()
}

/// The ID of the one music loop on the music bus. Fails if there is no loop or more than one.
fn music_loop(game: &Game, at: &str) -> SoundId {
    let loops: Vec<_> = sounds(&game.app.world)
        .into_iter()
        .filter(|sound| sound.bus.as_deref() == Some("music"))
        .collect();
    match loops.as_slice() {
        [MixedSound {
            id,
            path,
            looped: true,
            ..
        }] if path == MUSIC => *id,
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

/// Each file that played, with its bus.
#[derive(Default)]
struct Played(BTreeSet<PlayedFile>);

/// With no device, a one-shot ends when the mixer advances in `PostUpdate`. This system runs in
/// `Update`, after the scripts, so it sees each one-shot of the frame.
fn record_played(world: &mut World) {
    let sounds = sounds(world);
    let played = world.resource_or_default::<Played>();
    for MixedSound { path, bus, .. } in sounds {
        played.0.insert(PlayedFile { path, bus });
    }
}

/// Plays the game with `play`, and gives the sounds that played.
fn played_sounds(mut game: Game, play: impl FnOnce(&mut Game)) -> BTreeSet<PlayedFile> {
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
        .filter(|file| file.path != MUSIC)
        .collect();
    let on_effects = |path: &str| PlayedFile {
        path: path.to_owned(),
        bus: Some("effects".to_owned()),
    };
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

pub fn assert_near(actual: f32, expected: f32, at: &str) {
    assert!(
        (actual - expected).abs() < 1e-4,
        "{at}: {actual} is not {expected}"
    );
}

/// The volume of the music track, with no bus and no master volume.
fn track(game: &Game, music: SoundId) -> f32 {
    let mixer = game.app.world.get_resource::<AudioMixer>().unwrap();
    mixer.sound_volume(music).expect("the music plays")
}

pub fn bus(game: &Game, name: &str) -> f32 {
    let mixer = game.app.world.get_resource::<AudioMixer>().unwrap();
    mixer.bus_volume(&BusName::new(name).unwrap()).unwrap()
}

/// Sets the bus as the settings sliders do.
pub fn set_bus(game: &mut Game, name: &str, volume: f32) {
    let command = AudioCommand::SetBus(SetBusArgs {
        bus: BusName::new(name).unwrap(),
        volume: Some(Volume::new(volume).unwrap()),
        muted: None,
        seconds: FadeSeconds::ZERO,
    });
    apply_audio_command(&mut game.app.world, command).unwrap();
}

/// A way to close the pause menu, with its name.
type Close = (&'static str, fn(&mut Game));

#[test]
fn a_pause_fades_the_music_track_to_0_3_a_close_fades_it_back_and_the_bus_keeps_its_volume() {
    let closes: [Close; 3] = [
        ("resume", |game| game.press("Resume", Device::Mouse)),
        ("escape", |game| game.tap_key(KeyCode::Escape)),
        ("title", |game| {
            game.press("Title", Device::Keyboard);
            game.run(SCENE_CHANGE);
        }),
    ];
    for (close, close_menu) in closes {
        let mut game = Game::start_without_glooms();
        set_bus(&mut game, "music", 0.2);
        game.run(FADE_IN);
        let music = music_loop(&game, close);
        assert_near(track(&game, music), 1.0, close);

        game.tap_key(KeyCode::Escape);
        game.run(PAUSE_FADE / 2.0);
        let middle = track(&game, music);
        assert!(
            middle > PAUSED_MUSIC && middle < 1.0,
            "{close}: {middle} is not in the fade"
        );
        game.run(PAUSE_FADE / 2.0);
        assert_eq!(game.pause_reason(), Some(PauseReason::Game), "{close}");
        assert_near(track(&game, music), PAUSED_MUSIC, close);
        assert_near(bus(&game, "music"), 0.2, close);

        close_menu(&mut game);
        game.run(PAUSE_FADE);
        assert_eq!(game.pause_reason(), None, "{close}");
        assert_eq!(music_loop(&game, close), music);
        assert_near(track(&game, music), 1.0, close);
        assert_near(bus(&game, "music"), 0.2, close);
    }
}

#[test]
fn two_opens_and_closes_of_the_pause_menu_in_its_fades_end_the_track_at_1_and_keep_the_bus() {
    let mut game = Game::start_without_glooms();
    set_bus(&mut game, "music", 0.2);
    game.run(FADE_IN);
    let music = music_loop(&game, "the courtyard");

    // Each tap takes two frames, so each action comes a few frames into the fade before it.
    for round in 0..2 {
        game.tap_key(KeyCode::Escape);
        assert_eq!(game.pause_reason(), Some(PauseReason::Game), "open {round}");
        game.tap_key(KeyCode::Escape);
        game.run(FRAME);
        assert_eq!(game.pause_reason(), None, "close {round}");
        let fading = track(&game, music);
        assert!(
            fading > PAUSED_MUSIC && fading < 1.0,
            "close {round}: {fading} is not in a fade"
        );
    }

    game.run(PAUSE_FADE);
    assert_eq!(music_loop(&game, "after the fades"), music);
    assert_near(track(&game, music), 1.0, "after the fades");
    assert_near(bus(&game, "music"), 0.2, "after the fades");
}

#[test]
fn the_music_and_effects_sliders_change_the_volumes_of_their_buses() {
    let mut game = Game::from_title();
    game.press("Settings", Device::Keyboard);
    let music = game.slider("Music").expect("a music slider");
    assert_eq!(game.slider_value(music), 100.0);
    game.focus(music, Device::Keyboard);
    game.tap_key(KeyCode::Left);
    game.tap_key(KeyCode::Left);
    assert_near(bus(&game, "music"), 0.8, "music");

    let effects = game.slider("Effects").expect("an effects slider");
    game.focus(effects, Device::Gamepad);
    for _ in 0..3 {
        game.tap_gamepad(GamepadButton::DPadLeft);
    }
    assert_near(bus(&game, "effects"), 0.7, "effects");
    assert_near(bus(&game, "music"), 0.8, "music after effects");

    game.press("Back", Device::Mouse);
    game.press("Start", Device::Keyboard);
    game.run(SCENE_CHANGE);
    game.tap_key(KeyCode::Escape);
    game.press("Settings", Device::Keyboard);
    let pause_music = game
        .slider("Music")
        .expect("a music slider in the pause menu");
    let pause_effects = game
        .slider("Effects")
        .expect("an effects slider in the pause menu");
    assert_eq!(game.slider_value(pause_music), 80.0);
    assert_eq!(game.slider_value(pause_effects), 70.0);
}

#[test]
fn the_sliders_show_a_bus_volume_that_a_tool_set_while_the_settings_were_closed() {
    let mut game = Game::from_title();
    set_bus(&mut game, "music", 0.5);
    game.run(FRAME);

    game.press("Settings", Device::Keyboard);
    let music = game.slider("Music").expect("a music slider");
    assert_eq!(game.slider_value(music), 50.0);
    game.focus(music, Device::Keyboard);
    game.tap_key(KeyCode::Left);
    assert_near(bus(&game, "music"), 0.4, "music");
}
