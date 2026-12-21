//! Scripts use the audio buses, the master volume, sound volumes and fades of the mixer.

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_audio::{AudioMixer, SoundId};
use phi_core::App;
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::json;

const DT: f32 = 1.0 / 60.0;
const THEME: &str = "assets/music/theme.wav";
const MANIFEST: &str = "[project]\nname = 'Script audio'\n\
                        [audio.buses]\nmusic = {}\neffects = {}\n";

/// `SoundIds` gives 1 to the first play.
const FIRST: SoundId = SoundId::new(1);

/// The game with one entity that has the script `component`.
fn start(component: &str) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_audio/scripts/index.ts");
    let scene = json!({
        "version": 22,
        "entities": [{
            "name": "Audio",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": {} }],
        }],
    });
    let reader = MemoryReader::default();
    reader
        .insert(
            THEME,
            include_bytes!("../../../templates/3d/assets/sounds/jump.wav").to_vec(),
        )
        .unwrap();
    let mut app = LoadedProject::from_sources(
        MANIFEST,
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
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
