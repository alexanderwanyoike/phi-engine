use std::path::{Path, PathBuf};
use std::time::Duration;

use phi_asset::{AssetPath, AssetPlugin, AssetServer, Handle, MemoryReader};
use phi_audio::{is_sound_active, AudioMixer, AudioPlugin, AudioStats, Sound, SoundId, SoundIds};
use phi_core::{App, Stage};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptChanges, ScriptPlugin, ScriptRuntime, ScriptSource, SoundPaths};

const JUMP: &str = "assets/sounds/jump.wav";

fn app_with_sound(entry: PathBuf) -> (App, Handle<Sound>) {
    let reader = MemoryReader::default();
    reader
        .insert(
            JUMP,
            include_bytes!("../../../templates/3d/assets/sounds/jump.wav").to_vec(),
        )
        .unwrap();
    let mut app = App::new();
    app.insert_resource(SoundPaths::new([JUMP.to_owned()]))
        .insert_resource(AssetServer::new(reader))
        .add_plugin(AssetPlugin)
        .add_plugin(AudioPlugin { headless: true })
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<Sound>(JUMP).unwrap();
    server
        .wait_ready(&[AssetPath::new(JUMP).unwrap()], Duration::from_secs(2))
        .unwrap();
    (app, handle)
}

/// `SoundIds` gives 1 to the first play.
const FIRST: SoundId = SoundId::new(1);

fn played(app: &App) -> u64 {
    app.world.get_resource::<AudioStats>().unwrap().total_played
}

fn attach(app: &mut App, component: &str) {
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
}

#[test]
fn a_script_plays_the_handle_of_a_sound_file() {
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sound_player/index.ts");
    let (mut app, _) = app_with_sound(entry);
    attach(&mut app, "SoundPlayer");
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let stats = app.world.get_resource::<AudioStats>().unwrap();
    assert_eq!(stats.total_played, 1);
    assert_eq!(stats.last_sound.as_deref(), Some(JUMP));
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    assert_eq!(mixer.output_volume(FIRST), Some(1.0));
    // jump.wav lasts 0.14 s, so a sound that is not a loop ends in 20 frames.
    for _ in 0..20 {
        app.tick(1.0 / 60.0);
    }
    assert!(!is_sound_active(&app.world, FIRST));
}

#[test]
fn scripts_check_volume_and_stop_the_sound_by_its_id() {
    use phi_audio::AudioOutput;

    let entry =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sound_controls/index.ts");
    let (mut app, _) = app_with_sound(entry);
    attach(&mut app, "SoundControls");
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert!(!is_sound_active(&app.world, FIRST));
    assert!(!app
        .world
        .get_resource::<AudioOutput>()
        .unwrap()
        .is_playing(FIRST));
    assert_eq!(played(&app), 0);
    // Only the valid play got an ID, so the bad plays did not reach the mixer.
    assert_eq!(
        app.world.resource_or_default::<SoundIds>().allocate(),
        Some(SoundId::new(2))
    );
}

#[test]
fn a_scene_change_keeps_a_sound_and_a_script_reload_stops_it() {
    use std::collections::BTreeMap;
    use std::fs;

    use phi_audio::AudioOutput;
    use phi_core::Name;
    use phi_scene::{SceneDocument, SceneLibrary};

    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reload_sound");
    fs::create_dir_all(&folder).unwrap();
    let entry = folder.join("index.js");
    fs::write(
        &entry,
        r#"globalThis.__phiProtocolVersion = 45;
let started = false;
globalThis.__phiStep = () => {
  if (started) return '[]';
  started = true;
  return JSON.stringify([
    { op: 'play_sound', id: 1, path: 'assets/sounds/jump.wav', volume: 0.5, loop: true,
      bus: null, fade_in_seconds: 0 },
    { op: 'change_scene', path: 'scenes/title.scn' }
  ]);
};"#,
    )
    .unwrap();

    let (mut app, _) = app_with_sound(entry.clone());
    let scene: SceneDocument =
        serde_json::from_str(r#"{"version":4,"entities":[{"name":"Title"}]}"#).unwrap();
    app.insert_resource(SceneLibrary::new(BTreeMap::from([(
        "scenes/title.scn".to_owned(),
        scene,
    )])));
    app.step_frames(3, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert!(app.world.entities().iter().any(|&entity| app
        .world
        .get_component::<Name>(entity)
        .is_some_and(|name| name.0 == "Title")));
    let id = FIRST;
    assert!(app
        .world
        .get_resource::<AudioOutput>()
        .unwrap()
        .is_playing(id));

    fs::write(
        &entry,
        "globalThis.__phiProtocolVersion = 45; globalThis.__phiStep = () => '[]';",
    )
    .unwrap();
    app.world.resource_or_default::<ScriptChanges>().record();
    app.step_frames(3, 1.0 / 60.0);
    assert!(!app
        .world
        .get_resource::<AudioOutput>()
        .unwrap()
        .is_playing(id));
}

#[test]
fn a_bad_sound_command_does_not_stop_the_other_commands() {
    use std::fs;

    use phi_core::Name;

    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bad_sound_command");
    fs::create_dir_all(&folder).unwrap();
    let entry = folder.join("index.js");
    fs::write(
        &entry,
        r#"globalThis.__phiProtocolVersion = 45;
let started = false;
globalThis.__phiStep = () => {
  if (started) return '[]';
  started = true;
  return JSON.stringify([
    { op: 'play_sound', id: 1, path: 'assets/images/hero.png', volume: 1, loop: false,
      bus: null, fade_in_seconds: 0 },
    { op: 'play_sound', id: 2, path: 'assets/sounds/missing.wav', volume: 1, loop: false,
      bus: null, fade_in_seconds: 0 },
    { op: 'play_sound', id: 3, path: 'assets/sounds/jump.wav', volume: -1, loop: false,
      bus: null, fade_in_seconds: 0 },
    { op: 'spawn', local_id: -1, name: 'still running' }
  ]);
};"#,
    )
    .unwrap();
    let mut app = App::new();
    app.insert_resource(SoundPaths::new([JUMP.to_owned()]))
        .add_plugin(AudioPlugin { headless: true })
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    app.tick(1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime
        .first_error()
        .unwrap()
        .contains("assets/images/hero.png"));
    assert!(runtime.last_error().unwrap().contains("volume"));
    assert!(!is_sound_active(&app.world, FIRST));
    assert_eq!(played(&app), 0);
    assert!(app.world.entities().iter().any(|&entity| app
        .world
        .get_component::<Name>(entity)
        .is_some_and(|name| name.0 == "still running")));
}

#[test]
fn a_changed_sound_inventory_reaches_the_next_script_step() {
    let entry =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sound_inventory/index.ts");
    let (mut app, _) = app_with_sound(entry);
    app.world
        .get_resource_mut::<SoundPaths>()
        .unwrap()
        .replace([]);
    attach(&mut app, "SoundInventory");

    app.tick(1.0 / 60.0);
    assert_eq!(played(&app), 0);
    app.world
        .get_resource_mut::<SoundPaths>()
        .unwrap()
        .replace([JUMP.to_owned()]);
    app.tick(1.0 / 60.0);
    assert_eq!(played(&app), 1);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
}

/// The output volume of the first sound in the `Update` of the script step.
struct SeenInTheStep(Option<f32>);

#[test]
fn a_script_play_is_in_the_mixer_in_the_frame_of_its_step() {
    use std::fs;

    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sound_in_the_step");
    fs::create_dir_all(&folder).unwrap();
    let entry = folder.join("index.js");
    fs::write(
        &entry,
        r#"globalThis.__phiProtocolVersion = 45;
let started = false;
globalThis.__phiStep = () => {
  if (started) return '[]';
  started = true;
  return JSON.stringify([
    { op: 'play_sound', id: 1, path: 'assets/sounds/jump.wav', volume: 0.25, loop: true,
      bus: null, fade_in_seconds: 0 }
  ]);
};"#,
    )
    .unwrap();
    let (mut app, _) = app_with_sound(entry);
    app.add_system(Stage::Update, |world| {
        let volume = world
            .get_resource::<AudioMixer>()
            .unwrap()
            .output_volume(FIRST);
        world.insert_resource(SeenInTheStep(volume));
    });
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world.get_resource::<SeenInTheStep>().unwrap().0,
        Some(0.25)
    );
    app.step_frames(120, 1.0 / 60.0);
    assert!(is_sound_active(&app.world, FIRST));
}

/// Runs a script that writes the `audio` step data of each step into the name of an entity, and
/// gives the data of the steps that had it.
fn audio_of_the_steps(folder: &str, script: &str, frames: u32) -> Vec<serde_json::Value> {
    use std::fs;

    use phi_core::Name;

    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(folder);
    fs::create_dir_all(&folder).unwrap();
    let entry = folder.join("index.js");
    fs::write(&entry, script).unwrap();
    let (mut app, _) = app_with_sound(entry);
    app.step_frames(frames, 1.0 / 60.0);
    let mut steps: Vec<(u64, serde_json::Value)> = app
        .world
        .entities()
        .iter()
        .filter_map(|&entity| app.world.get_component::<Name>(entity))
        .filter_map(|name| name.0.split_once(' '))
        .map(|(step, audio)| (step.parse().unwrap(), serde_json::from_str(audio).unwrap()))
        .collect();
    steps.sort_by_key(|(step, _)| *step);
    steps
        .into_iter()
        .map(|(_, audio)| audio)
        .filter(|audio| !audio.is_null())
        .collect()
}

#[test]
fn the_step_data_has_the_audio_state_in_the_first_step_and_after_each_change() {
    use serde_json::json;

    let audio = audio_of_the_steps(
        "audio_step_data",
        r#"globalThis.__phiProtocolVersion = 45;
let step = 0;
globalThis.__phiStep = (json) => {
  step += 1;
  const audio = JSON.stringify(JSON.parse(json).audio ?? null);
  const commands = [{ op: 'spawn', local_id: -step, name: `${step} ${audio}` }];
  if (step === 1) {
    commands.push({ op: 'play_sound', id: 1, path: 'assets/sounds/jump.wav', volume: 0.5,
      loop: false, bus: null, fade_in_seconds: 0 });
  }
  return JSON.stringify(commands);
};"#,
        30,
    );
    assert_eq!(
        audio,
        [
            json!({ "volume": 1, "buses": [], "sounds": [] }),
            json!({ "volume": 1, "buses": [], "sounds": [
                { "id": 1, "volume": 0.5, "playing": true, "stopping": false }
            ] }),
            json!({ "volume": 1, "buses": [], "sounds": [
                { "id": 1, "volume": 0.5, "playing": false, "stopping": false }
            ] }),
        ]
    );
}

#[test]
fn a_failed_step_gets_the_audio_state_again() {
    use serde_json::json;

    let audio = audio_of_the_steps(
        "audio_step_retry",
        r#"globalThis.__phiProtocolVersion = 45;
let step = 0;
globalThis.__phiStep = (json) => {
  step += 1;
  if (step === 2) throw new Error('Reject the second step');
  const audio = JSON.stringify(JSON.parse(json).audio ?? null);
  return JSON.stringify([{ op: 'spawn', local_id: -step, name: `${step} ${audio}` }]);
};"#,
        4,
    );
    let state = json!({ "volume": 1, "buses": [], "sounds": [] });
    assert_eq!(audio, [state.clone(), state]);
}

#[test]
fn a_step_after_an_audio_command_has_the_audio_state_also_with_no_change() {
    use serde_json::json;

    let audio = audio_of_the_steps(
        "audio_after_a_command",
        r#"globalThis.__phiProtocolVersion = 45;
let step = 0;
globalThis.__phiStep = (json) => {
  step += 1;
  const audio = JSON.stringify(JSON.parse(json).audio ?? null);
  const commands = [{ op: 'spawn', local_id: -step, name: `${step} ${audio}` }];
  if (step === 1) {
    commands.push({ op: 'play_sound', id: 1, path: 'assets/sounds/jump.wav', volume: 1,
      loop: true, bus: null, fade_in_seconds: 0 });
  }
  if (step === 2) commands.push({ op: 'set_audio_volume', volume: 1 });
  if (step === 3) commands.push({ op: 'set_sound_volume', id: 1, volume: 1, seconds: 0 });
  return JSON.stringify(commands);
};"#,
        6,
    );
    let playing = json!({ "volume": 1, "buses": [], "sounds": [
        { "id": 1, "volume": 1, "playing": true, "stopping": false }
    ] });
    assert_eq!(
        audio,
        [
            json!({ "volume": 1, "buses": [], "sounds": [] }),
            playing.clone(),
            playing.clone(),
            playing,
        ]
    );
}
