//! Scripts use the audio buses, the master volume, sound volumes and fades of the mixer.

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_audio::{is_sound_active, AudioMixer, SoundId, SoundIds};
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
