use std::path::Path;
use std::time::Duration;

use phi_asset::{AssetPath, AssetPlugin, AssetServer, MemoryReader};
use phi_audio::{AudioPlugin, PlaySound, Sound};
use phi_core::{App, Stage};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const JUMP: &str = "assets/sounds/jump.wav";

#[test]
fn a_script_plays_the_handle_of_a_sound_file() {
    let reader = MemoryReader::default();
    reader
        .insert(
            JUMP,
            include_bytes!("../../../templates/3d/assets/sounds/jump.wav").to_vec(),
        )
        .unwrap();
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sound_player/index.ts");
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AssetPlugin)
        .add_plugin(AudioPlugin { headless: true })
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<Sound>(JUMP).unwrap();
    server
        .wait_ready(&[AssetPath::new(JUMP).unwrap()], Duration::from_secs(2))
        .unwrap();
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "SoundPlayer".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.add_system(Stage::Update, |world| {
        let sounds = world.drain_events::<PlaySound>();
        world.insert_resource(sounds);
    });
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let sounds = app.world.get_resource::<Vec<PlaySound>>().unwrap();
    assert_eq!(sounds.len(), 1);
    assert_eq!(sounds[0].sound, handle);
    assert_eq!(sounds[0].volume, 1.0);
    assert!(!sounds[0].looped);
}
