use std::collections::HashMap;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_audio::{
    apply_audio_command, AudioCommand, AudioMixer, AudioSettings, BusName, FadeSeconds, SoundId,
    SoundIds,
};
use phi_core::{EntityHashMap, World};
use serde_json::{json, Value};

use crate::bridge::{apply_runtime_commands, CommandEffects, RuntimeCommand};
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::transform_sync::TransformSync;
use crate::wire_audio::PlaySoundCommand;

/// A world with a mixer with the buses `music` and `effects`.
fn world() -> World {
    let settings: AudioSettings =
        serde_json::from_value(json!({ "buses": { "music": {}, "effects": {} } })).unwrap();
    let mut world = World::new();
    world.insert_resource(AudioMixer::new(&settings));
    world
}

/// Applies the wire commands, and gives the texts of the errors.
fn apply(world: &mut World, commands: Value) -> Vec<String> {
    let commands: Vec<RuntimeCommand> = serde_json::from_value(commands).unwrap();
    apply_runtime_commands(
        world,
        &mut HashMap::new(),
        &mut EntityHashMap::default(),
        &mut Vec::new(),
        CommandEffects {
            ui: &mut ScriptUi::default(),
            transforms: &mut TransformSync::default(),
            sounds: &mut ScriptSounds::default(),
        },
        commands,
    )
    .iter()
    .map(ToString::to_string)
    .collect()
}

#[test]
fn rust_refuses_an_unknown_bus_a_bad_bus_name_and_a_bad_volume_from_the_wire() {
    let mut world = world();
    let errors = apply(
        &mut world,
        json!([
            { "op": "set_bus", "bus": "musik", "volume": 0.5, "seconds": 0 },
            { "op": "set_bus", "bus": "Music Bus", "seconds": 0 },
            { "op": "set_audio_volume", "volume": -1 },
            { "op": "set_bus", "bus": "music", "volume": 0.5, "muted": true, "seconds": 0 },
        ]),
    );
    assert_eq!(
        errors,
        [
            "phi.toml has no audio bus musik. It has effects, music. Did you mean music? Phi \
             reads phi.toml at start, so restart the game after you add a bus.",
            "\"Music Bus\" needs 1 to 32 letters, digits, _ or -, starting with a letter, such as \
             music.",
            "volume needs a finite value of 0 or more, such as 0.8. It got -1.",
        ]
    );
    let mixer = world.get_resource::<AudioMixer>().unwrap();
    let effects = BusName::new("effects").unwrap();
    let music = BusName::new("music").unwrap();
    assert_eq!(mixer.volume(), 1.0);
    assert_eq!(
        mixer.buses().collect::<Vec<_>>(),
        [(&effects, 1.0, false), (&music, 0.5, true)]
    );
}

#[test]
fn rust_refuses_a_bad_time_from_the_wire_with_the_seconds_error() {
    let mut world = world();
    let errors = apply(
        &mut world,
        json!([
            { "op": "set_bus", "bus": "music", "volume": 0.5, "seconds": -1 },
            { "op": "stop_bus", "bus": "music", "fade_seconds": -2 },
            { "op": "stop_sound", "id": 1, "fade_seconds": -3 },
        ]),
    );
    let rule = "seconds needs a finite value of 0 or more, such as 0.5.";
    assert_eq!(
        errors,
        [-1, -2, -3].map(|time| format!("{rule} It got {time}."))
    );
}

#[test]
fn rust_refuses_a_bad_play_volume_from_the_wire_with_the_volume_error() {
    let mut world = world();
    let errors = apply(
        &mut world,
        json!([
            { "op": "play_sound", "id": 1, "path": "assets/sounds/jump.wav", "volume": -1,
              "loop": false, "bus": null, "fade_in_seconds": 0 },
        ]),
    );
    assert_eq!(
        errors,
        ["volume needs a finite value of 0 or more, such as 0.8. It got -1."]
    );
}

#[test]
fn rust_refuses_a_bad_sound_volume_a_bad_sound_fade_time_and_a_bad_fade_in_from_the_wire() {
    let mut world = world();
    let errors = apply(
        &mut world,
        json!([
            { "op": "set_sound_volume", "id": 1, "volume": -1, "seconds": 0 },
            { "op": "set_sound_volume", "id": 1, "volume": 0.5, "seconds": -2 },
            { "op": "play_sound", "id": 2, "path": "assets/sounds/jump.wav", "volume": 1,
              "loop": false, "bus": null, "fade_in_seconds": -3 },
        ]),
    );
    assert_eq!(
        errors,
        [
            "volume needs a finite value of 0 or more, such as 0.8. It got -1.",
            "seconds needs a finite value of 0 or more, such as 0.5. It got -2.",
            "seconds needs a finite value of 0 or more, such as 0.5. It got -3.",
        ]
    );
}

#[test]
fn a_script_play_on_an_unknown_bus_loads_no_file_and_takes_no_sound_id() {
    let mut world = world();
    world.insert_resource(AssetServer::new(MemoryReader::default()));
    let errors = apply(
        &mut world,
        json!([
            { "op": "play_sound", "id": 1, "path": "assets/sounds/jump.wav", "volume": 1,
              "loop": true, "bus": "musik", "fade_in_seconds": 0 },
        ]),
    );
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("Did you mean music?"), "{}", errors[0]);
    let server = world.get_resource::<AssetServer>().unwrap();
    let path = AssetPath::new("assets/sounds/jump.wav").unwrap();
    assert_eq!(server.state(&path), None);
    let next = world.resource_or_default::<SoundIds>().allocate();
    assert_eq!(next, Some(SoundId::new(1)));
}

/// Plays the script sound 1 at `volume` and gives its mixer ID.
fn play(world: &mut World, sounds: &mut ScriptSounds, volume: f32) -> SoundId {
    world.insert_resource(AssetServer::new(MemoryReader::default()));
    let command: PlaySoundCommand = serde_json::from_value(json!({
        "id": 1, "path": "assets/sounds/jump.wav", "volume": volume, "loop": true,
        "bus": null, "fade_in_seconds": 0
    }))
    .unwrap();
    sounds.play(world, &command).unwrap();
    SoundId::new(1)
}

/// A stop from a tool, which the scripts do not know.
fn tool_stop(world: &mut World, id: SoundId) {
    let stop = AudioCommand::Stop {
        id,
        fade: FadeSeconds::ZERO,
    };
    apply_audio_command(world, stop).unwrap();
}

/// The volume of the script sound 1 in the next step.
fn step_volume(world: &World, sounds: &mut ScriptSounds) -> Value {
    let audio = sounds.refresh(world, false).expect("a change to send");
    serde_json::to_value(audio).unwrap()["sounds"][0]["volume"].clone()
}

#[test]
fn a_tool_stop_before_the_next_step_leaves_the_play_volume_for_the_script() {
    let mut world = world();
    let mut sounds = ScriptSounds::default();
    let id = play(&mut world, &mut sounds, 0.8);
    tool_stop(&mut world, id);
    assert_eq!(step_volume(&world, &mut sounds), json!(0.8_f32));
}

#[test]
fn a_tool_stop_before_the_next_step_leaves_the_set_volume_for_the_script() {
    let mut world = world();
    let mut sounds = ScriptSounds::default();
    let id = play(&mut world, &mut sounds, 0.8);
    step_volume(&world, &mut sounds);
    sounds.set_volume(&mut world, 1, 0.3, 0.0).unwrap();
    tool_stop(&mut world, id);
    assert_eq!(step_volume(&world, &mut sounds), json!(0.3_f32));
}
