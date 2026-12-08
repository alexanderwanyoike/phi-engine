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

#[test]
fn scripts_check_volume_and_stop_the_sound_by_its_id() {
    use phi_audio::{AudioOutput, AudioStats, StopSound};

    let reader = MemoryReader::default();
    reader
        .insert(
            JUMP,
            include_bytes!("../../../templates/3d/assets/sounds/jump.wav").to_vec(),
        )
        .unwrap();
    let entry =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sound_controls/index.ts");
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AssetPlugin)
        .add_plugin(AudioPlugin { headless: true })
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.load::<Sound>(JUMP).unwrap();
    server
        .wait_ready(&[AssetPath::new(JUMP).unwrap()], Duration::from_secs(2))
        .unwrap();
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "SoundControls".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.add_system(Stage::Update, |world| {
        let plays = world.drain_events::<PlaySound>();
        let stops = world.drain_events::<StopSound>();
        for event in &plays {
            world.send_event(*event);
        }
        for event in &stops {
            world.send_event(*event);
        }
        world.insert_resource((plays, stops));
    });
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let (plays, stops) = app
        .world
        .get_resource::<(Vec<PlaySound>, Vec<StopSound>)>()
        .unwrap();
    assert_eq!(plays.len(), 1);
    assert_eq!(plays[0].volume, 0.25);
    assert!(plays[0].looped);
    assert_eq!(stops.len(), 1);
    assert_eq!(stops[0].id, plays[0].id);
    assert!(!app
        .world
        .get_resource::<AudioOutput>()
        .unwrap()
        .is_playing(plays[0].id));
    assert_eq!(
        app.world.get_resource::<AudioStats>().unwrap().total_played,
        1
    );
}
