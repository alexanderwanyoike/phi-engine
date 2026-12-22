//! Scripts use the audio buses, the master volume, sound volumes and fades of the mixer.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_audio::{is_sound_active, AudioMixer, BusName, Sound, SoundId, SoundIds};
use phi_core::{App, Name};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;
const THEME: &str = "assets/music/theme.wav";
/// `SoundIds` gives 1 to the first play.
const FIRST: SoundId = SoundId::new(1);

/// A scene with one entity that has the script `component` with `props`.
fn scene(name: &str, component: &str, props: &Value) -> String {
    json!({
        "version": 22,
        "entities": [{
            "name": name,
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": props }],
        }],
    })
    .to_string()
}

/// The game with one entity that has the script `component`.
fn start(component: &str) -> App {
    start_scenes(&[("scenes/main.scn", scene("Audio", component, &json!({})))])
}

/// The game with the buses `music` and `effects` and these scenes. The first is the entry scene.
fn start_scenes(scenes: &[(&str, String)]) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_audio/scripts/index.ts");
    let manifest = format!(
        "[project]\nname = 'Script audio'\nentry_scene = '{}'\n\
         [audio.buses]\nmusic = {{}}\neffects = {{}}\n",
        scenes[0].0
    );
    let reader = MemoryReader::default();
    reader
        .insert(
            THEME,
            include_bytes!("../../../templates/3d/assets/sounds/jump.wav").to_vec(),
        )
        .unwrap();
    let scenes = scenes
        .iter()
        .map(|(path, scene)| ((*path).to_owned(), scene.clone()))
        .collect();
    let mut app = LoadedProject::from_sources(
        &manifest,
        scenes,
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.load::<Sound>(THEME).unwrap();
    server
        .wait_ready(&[AssetPath::new(THEME).unwrap()], Duration::from_secs(2))
        .unwrap();
    app.startup();
    app.tick(DT);
    app
}

/// The names of the entities in the world.
fn names(app: &App) -> Vec<String> {
    let mut names: Vec<String> = app
        .world
        .entities()
        .into_iter()
        .filter_map(|entity| app.world.get_component::<Name>(entity))
        .map(|name| name.0.clone())
        .collect();
    names.sort();
    names
}

/// The values that a script reported in the name of an entity, after `label`.
fn report(app: &App, label: &str) -> Value {
    let prefix = format!("{label} ");
    let json = names(app)
        .into_iter()
        .find_map(|name| name.strip_prefix(&prefix).map(str::to_owned))
        .unwrap_or_else(|| panic!("no report {label} in {:?}", names(app)));
    serde_json::from_str(&json).unwrap()
}

fn assert_near(value: &Value, expected: f64) {
    let value = value.as_f64().expect("a number");
    assert!((value - expected).abs() < 1e-6, "{value} is not {expected}");
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

#[test]
fn a_loop_at_0_8_on_a_music_bus_at_half_gives_0_4() {
    let app = start("MusicAtHalf");
    assert_eq!(script_error(&app), None);
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    let volume = mixer
        .output_volume(FIRST)
        .expect("the loop is in the mixer");
    assert!((volume - 0.4).abs() < 1e-6, "{volume}");
}

#[test]
fn a_return_to_the_first_scene_starts_no_second_music_loop() {
    let title = scene(
        "Title",
        "MusicScene",
        &json!({ "next": "scenes/courtyard.scn" }),
    );
    let courtyard = scene(
        "Courtyard",
        "MusicScene",
        &json!({ "next": "scenes/title.scn" }),
    );
    let mut app = start_scenes(&[
        ("scenes/title.scn", title),
        ("scenes/courtyard.scn", courtyard),
    ]);
    let mut visits = vec![names(&app)];
    for _ in 0..20 {
        app.tick(DT);
        let current = names(&app);
        if visits.last() != Some(&current) {
            visits.push(current);
        }
    }
    assert_eq!(script_error(&app), None);
    assert_eq!(visits, [["Title"], ["Courtyard"], ["Title"]]);
    assert!(is_sound_active(&app.world, FIRST));
    assert_eq!(
        app.world.resource_or_default::<SoundIds>().allocate(),
        Some(SoundId::new(2)),
        "the music module started a second loop"
    );
}

#[test]
fn the_master_volume_and_bus_getters_give_a_set_at_once_and_the_step_data_after_a_fade() {
    let mut app = start("BusGetters");
    for _ in 0..70 {
        app.tick(DT);
    }
    assert_eq!(script_error(&app), None);

    let set = report(&app, "set");
    assert_near(&set["volume"], 0.9);
    assert_near(&set["music"], 0.5);
    assert_eq!(set["muted"], true);
    assert_near(&set["effects"], 1.0);
    assert_eq!(set["same"], true);

    // The first update is in the frame of onStart, before the mixer advances the fade.
    let next = report(&app, "next");
    assert_eq!(
        next,
        json!({ "volume": next["volume"], "music": 0.5, "muted": true, "effects": 1 })
    );
    assert_near(&next["volume"], 0.9);
    let fading = report(&app, "fading")["effects"].as_f64().unwrap();
    assert!(fading > 0.2 && fading < 1.0, "{fading} is not in the fade");

    let faded = report(&app, "faded");
    assert_near(&faded["effects"], 0.2);
    assert_eq!(report(&app, "stopping"), json!({ "playing": true }));
    assert_eq!(report(&app, "stopped"), json!({ "playing": false }));
    assert!(!is_sound_active(&app.world, FIRST));
}

#[test]
fn the_sound_getters_give_a_set_at_once_the_step_data_after_a_fade_and_the_end_of_a_one_shot() {
    let mut app = start("SoundGetters");
    for _ in 0..70 {
        app.tick(DT);
    }
    assert_eq!(script_error(&app), None);

    assert_eq!(
        report(&app, "start"),
        json!({
            "loop": { "volume": 0.8, "playing": true, "bus": "music" },
            "fadeIn": { "volume": 0, "playing": true, "bus": null },
            "oneShot": { "volume": 1, "playing": true, "bus": null },
        })
    );
    assert_eq!(report(&app, "set"), json!({ "set": 0.6, "fade": 0.6 }));

    let faded = report(&app, "faded");
    assert_near(&faded["loop"]["volume"], 0.3);
    assert_near(&faded["fadeIn"]["volume"], 1.0);
    assert_eq!(faded["oneShot"]["playing"], false);
    assert_eq!(
        report(&app, "stopping"),
        json!({ "fadeIn": true, "loop": false })
    );
    assert_eq!(report(&app, "stopped"), json!({ "fadeIn": false }));
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    for id in 1..=3 {
        assert_eq!(mixer.sound_state(SoundId::new(id)), None, "sound {id}");
    }
}

#[test]
fn an_unknown_bus_in_a_javascript_game_gives_an_error_with_the_buses_of_phi_toml() {
    let app = start("UnknownBus");
    assert_eq!(script_error(&app), None);
    let rule = "needs a bus of [audio.buses] in phi.toml, such as music.";
    let buses = "The buses are effects, music.";
    assert_eq!(
        report(&app, "unknown bus"),
        format!("Error: Audio.bus {rule} It got musik. {buses}")
    );
    assert_eq!(
        report(&app, "unknown play"),
        format!("Error: Audio.play {rule} It got sfx. {buses}")
    );
    assert!(!is_sound_active(&app.world, FIRST));
}

#[test]
fn bad_volumes_times_and_values_give_the_errors_of_the_api_review_at_the_call() {
    let mut app = start("AudioMessages");
    assert_eq!(script_error(&app), None);
    assert_eq!(
        report(&app, "messages"),
        json!([
            "RangeError: AudioBus.volume needs a volume of 0 or more, such as 0.5. It got -0.5.",
            "RangeError: AudioBus.fadeTo needs a time of 0 seconds or more, such as 0.5. It got -1.",
            "RangeError: Audio.volume needs a volume of 0 or more, such as 0.8. It got NaN.",
            "RangeError: PlayingSound.stop needs a fade time of 0 seconds or more, such as 1. \
             It got Infinity.",
            "RangeError: AudioBus.fadeTo needs a volume of 0 or more, such as 0.5. It got -1.",
            "RangeError: AudioBus.stopAll needs a fade time of 0 seconds or more, such as 1. \
             It got -1.",
            "RangeError: PlayingSound.volume needs a volume of 0 or more, such as 0.5. It got -1.",
            "RangeError: PlayingSound.fadeTo needs a time of 0 seconds or more, such as 0.5. \
             It got NaN.",
            "RangeError: Audio.play needs a fade-in time of 0 seconds or more, such as 1. \
             It got -1.",
            "RangeError: AudioBus.volume needs a volume that fits in a 32-bit float, such as 0.5. \
             It got 1e+100.",
            "TypeError: AudioBus.muted needs true or false. It got \"yes\".",
        ])
    );
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    let music = BusName::new("music").unwrap();
    assert_eq!(mixer.bus_volume(&music), Some(1.0));
    assert_eq!(mixer.volume(), 1.0);
    assert_eq!(mixer.sound_volume(FIRST), Some(1.0));
    assert_eq!(
        app.world.resource_or_default::<SoundIds>().allocate(),
        Some(SoundId::new(2)),
        "a refused play reached the mixer"
    );
}

#[test]
fn a_volume_change_of_a_stopping_sound_does_nothing_but_a_bad_value_still_throws() {
    let app = start("StoppingSound");
    assert_eq!(script_error(&app), None);
    assert_eq!(
        report(&app, "stopping"),
        json!({
            "set": 0.8,
            "faded": 0.8,
            "playing": true,
            "error": "PlayingSound.volume needs a volume of 0 or more, such as 0.5. It got -1.",
        })
    );
    assert_eq!(
        report(&app, "bus stopping"),
        json!({ "fading": { "volume": 0.8, "playing": true }, "stopped": false })
    );
}

#[test]
fn options_that_are_not_objects_in_a_javascript_game_give_a_type_error_at_the_call() {
    let app = start("BadOptions");
    assert_eq!(script_error(&app), None);
    let stop = "needs the fade time in { fadeSeconds }, such as { fadeSeconds: 1 }.";
    let fade = "needs the time in { seconds }, such as { seconds: 0.5 }.";
    assert_eq!(
        report(&app, "bad options"),
        json!([
            format!("TypeError: PlayingSound.stop {stop} It got 1."),
            format!("TypeError: PlayingSound.stop {stop} It got null."),
            format!("TypeError: AudioBus.stopAll {stop} It got 1."),
            format!("TypeError: AudioBus.fadeTo {fade} It got 0.4."),
            format!("TypeError: PlayingSound.fadeTo {fade} It got undefined."),
        ])
    );
    assert_eq!(
        report(&app, "strings"),
        json!([
            "RangeError: AudioBus.volume needs a volume of 0 or more, such as 0.5. It got \"0.5\".",
            format!("TypeError: PlayingSound.stop {stop} It got \"1\"."),
        ])
    );
    assert_eq!(report(&app, "after bad options"), json!(true));
    assert_eq!(report(&app, "no options"), json!("no error"));
    assert_eq!(report(&app, "stopped"), json!(false));
}

#[test]
fn a_string_mute_in_a_javascript_game_shows_in_quotes_in_the_error() {
    let app = start("BadOptions");
    assert_eq!(
        report(&app, "string mute"),
        json!("TypeError: AudioBus.muted needs true or false. It got \"false\".")
    );
}

#[test]
fn a_null_fade_time_in_a_javascript_game_gives_a_range_error() {
    let app = start("BadOptions");
    assert_eq!(
        report(&app, "null fade"),
        json!(
            "RangeError: PlayingSound.stop needs a fade time of 0 seconds or more, such as 1. \
             It got null."
        )
    );
}

#[test]
fn a_bus_that_a_step_sets_and_fades_back_to_its_last_value_gives_the_value_of_the_mixer() {
    let mut app = start("BusFadeBack");
    for _ in 0..6 {
        app.tick(DT);
    }
    assert_eq!(script_error(&app), None);
    assert_eq!(report(&app, "seen"), json!([1, 1, 0, 1, 1, 1]));
}

#[test]
fn audio_calls_before_the_first_step_give_an_error_and_change_nothing() {
    let app = start("EarlyAudio");
    assert_eq!(script_error(&app), None);
    let error = "Error: Use Audio during a game step, such as in onStart().";
    assert_eq!(report(&app, "early"), json!([error, error, error, error]));
    assert_eq!(report(&app, "volume"), json!(1));
}

#[test]
fn a_stop_that_rust_drops_with_a_failed_step_does_not_block_later_volume_changes() {
    let mut app = start("StopDropped");
    for _ in 0..7 {
        app.tick(DT);
    }
    let error = script_error(&app).expect("the step of the stop fails");
    assert!(error.contains("This step fails"), "{error}");
    assert_eq!(
        report(&app, "after a dropped stop"),
        json!({ "volume": 0.3, "playing": true })
    );
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    assert_eq!(mixer.sound_volume(FIRST), Some(0.3));
}

#[cfg(feature = "live_tools")]
#[test]
fn a_tool_that_sets_a_bus_and_back_between_two_steps_leaves_the_getter_at_the_mixer_value() {
    use phi_engine::rpc::{ProjectFolder, RpcDispatcher};

    let mut app = start("BusWatch");
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    let mut rpc = RpcDispatcher::new(64, 64, folder);
    let mut set_music = |app: &mut App, volume: f64| {
        rpc.dispatch(
            app,
            "audio.set_bus",
            json!({ "bus": "music", "volume": volume }),
        )
        .unwrap();
    };
    // The first volume comes from the step in `start`, so the loop gives the other five.
    for step in 0..5 {
        if step == 2 {
            set_music(&mut app, 0.2);
            set_music(&mut app, 1.0);
        }
        if step == 4 {
            set_music(&mut app, 0.2);
        }
        app.tick(DT);
    }
    assert_eq!(script_error(&app), None);
    let seen = report(&app, "seen");
    let seen = seen.as_array().expect("six volumes");
    for (value, expected) in seen.iter().zip([1.0, 1.0, 1.0, 1.0, 1.0, 0.2]) {
        assert_near(value, expected);
    }
    let music = BusName::new("music").unwrap();
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    assert_near(&json!(mixer.bus_volume(&music).unwrap()), 0.2);
}
