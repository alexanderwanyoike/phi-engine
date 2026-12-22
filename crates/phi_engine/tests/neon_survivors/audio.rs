//! The music and the effects of Neon Survivors, on the buses of its `phi.toml`.

use std::collections::BTreeSet;

use phi_audio::AudioMixer;
use phi_core::{App, Stage, World};
use phi_engine::asset::AssetServer;
use phi_input::InputState;

use crate::{run_for, start_after_loads, FRAME};

const MUSIC: &str = "assets/music/urban-shop.ogg";
const SHOT: &str = "assets/sounds/shoot.wav";
const DASH: &str = "assets/sounds/dash.wav";

/// A sound in the mixer: its file, its bus and whether it loops.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct MixedSound {
    path: String,
    bus: Option<String>,
    looped: bool,
}

fn sounds(world: &World) -> Vec<MixedSound> {
    let mixer = world.get_resource::<AudioMixer>().unwrap();
    let server = world.get_resource::<AssetServer>().unwrap();
    mixer
        .sounds()
        .map(|sound| MixedSound {
            path: server
                .path(sound.sound)
                .map_or_else(String::new, ToString::to_string),
            bus: sound.bus.map(|bus| bus.as_str().to_owned()),
            looped: sound.looped,
        })
        .collect()
}

/// Each sound that was in the mixer.
#[derive(Default)]
struct Played(BTreeSet<MixedSound>);

/// With no device, a one-shot ends when the mixer advances in `PostUpdate`. This system runs in
/// `Update`, after the scripts, so it sees each one-shot of the frame.
fn record_played(world: &mut World) {
    let sounds = sounds(world);
    world.resource_or_default::<Played>().0.extend(sounds);
}

/// Dashes one time and shoots for `seconds` of game time, and gives the sounds that played.
fn dash_and_shoot_for(app: &mut App, seconds: f32) -> BTreeSet<MixedSound> {
    app.add_system(Stage::Update, record_played);
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_action("dash", true);
    input.set_synthetic_action("shoot", true);
    run_for(app, FRAME);
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_action("dash", false);
    run_for(app, seconds);
    app.world.resource_or_default::<Played>().0.clone()
}

#[test]
fn a_shot_and_a_dash_play_on_the_effects_bus_and_the_music_loop_plays_on_the_music_bus() {
    let mut app = start_after_loads();
    let played = dash_and_shoot_for(&mut app, 1.0);

    let shot = MixedSound {
        path: SHOT.to_owned(),
        bus: Some("effects".to_owned()),
        looped: false,
    };
    let dash = MixedSound {
        path: DASH.to_owned(),
        ..shot.clone()
    };
    for effect in [&shot, &dash] {
        assert!(
            played.contains(effect),
            "no {} on the effects bus: {played:?}",
            effect.path
        );
    }
    let not_on_effects: Vec<_> = played
        .iter()
        .filter(|sound| sound.path != MUSIC && sound.bus.as_deref() != Some("effects"))
        .collect();
    assert!(
        not_on_effects.is_empty(),
        "effects that are not on the effects bus: {not_on_effects:?}"
    );
    let music: Vec<_> = sounds(&app.world)
        .into_iter()
        .filter(|sound| sound.bus.as_deref() == Some("music"))
        .collect();
    let music_loop = MixedSound {
        path: MUSIC.to_owned(),
        bus: Some("music".to_owned()),
        looped: true,
    };
    assert_eq!(music, [music_loop], "not one music loop on the music bus");
}
