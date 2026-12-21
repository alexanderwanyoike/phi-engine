//! Tests the desktop project watcher with real files and asset handles.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use phi_asset::{Asset, AssetServer, Handle};
use phi_core::App;
use phi_engine::{LoadedProject, MANIFEST_FILE};
use phi_scene::Image;

const FRAME: f32 = 1.0 / 60.0;
const IMAGE: &str = "assets/images/nested/hero.png";
const RED: &[u8] = include_bytes!("fixtures/asset_reload/red.png");
const BLUE: &[u8] = include_bytes!("fixtures/asset_reload/blue.png");

fn project() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    fs::create_dir_all(path.join("scenes")).unwrap();
    fs::create_dir_all(path.join("assets/images/nested")).unwrap();
    fs::write(
        path.join(MANIFEST_FILE),
        "[project]\nname = \"Asset reload\"\nentry_scene = \"scenes/main.scn\"\nscripts_entry = \"scripts/index.ts\"\n",
    )
    .unwrap();
    fs::write(
        path.join("scenes/main.scn"),
        "{\"version\":1,\"entities\":[]}",
    )
    .unwrap();
    folder
}

fn start(project: &Path) -> App {
    let mut app = LoadedProject::load(project)
        .unwrap()
        .build_app(true)
        .unwrap();
    app.startup();
    app.step_frames(1, FRAME);
    app
}

fn server(app: &App) -> &AssetServer {
    app.world.get_resource::<AssetServer>().unwrap()
}

fn wait_for(app: &mut App, description: &str, mut ready: impl FnMut(&App) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !ready(app) {
        assert!(Instant::now() < deadline, "{description}");
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn load<T: Asset>(app: &mut App, path: &str) -> Handle<T> {
    let handle = app
        .world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .load::<T>(path)
        .unwrap();
    wait_for(app, path, |app| {
        server(app).assets::<T>().get(handle).is_some()
    });
    handle
}

#[test]
fn a_png_save_raises_the_version_of_the_same_handle() {
    let project = project();
    let file = project.path().join(IMAGE);
    fs::write(&file, RED).unwrap();
    let mut app = start(project.path());
    let handle = load::<Image>(&mut app, IMAGE);
    let initial = server(&app).assets::<Image>();
    let version = initial.version(handle).unwrap();
    assert_eq!(
        &initial.get(handle).unwrap().mips().unwrap()[0][..4],
        &[240, 20, 30, 255]
    );

    fs::write(&file, BLUE).unwrap();
    wait_for(&mut app, "the saved PNG did not reload", |app| {
        server(app)
            .assets::<Image>()
            .version(handle)
            .is_some_and(|v| v > version)
    });

    let current = server(&app).assets::<Image>();
    assert_eq!(
        &current.get(handle).unwrap().mips().unwrap()[0][..4],
        &[30, 60, 230, 255]
    );
    assert_eq!(server(&app).path(handle).unwrap().to_string(), IMAGE);
    let frame = app.world.get_resource::<phi_render::FrameDesc>().unwrap();
    assert_eq!(frame.assets.images.version(handle), current.version(handle));
}

fn save(file: &Path, bytes: &[u8]) {
    let temporary = file.with_extension("new");
    fs::write(&temporary, bytes).unwrap();
    fs::rename(temporary, file).unwrap();
}

fn version<T: Asset>(app: &App, handle: Handle<T>) -> u32 {
    server(app).assets::<T>().version(handle).unwrap()
}

#[test]
fn a_javascript_game_reloads_assets_without_a_names_file() {
    let project = project();
    let root = project.path();
    let manifest = root.join(MANIFEST_FILE);
    let text = fs::read_to_string(&manifest).unwrap();
    fs::write(&manifest, text.replace("index.ts", "index.js")).unwrap();
    let file = root.join(IMAGE);
    fs::write(&file, RED).unwrap();
    let mut app = start(root);
    let handle = load::<Image>(&mut app, IMAGE);
    let initial = version(&app, handle);

    save(&file, BLUE);
    wait_for(
        &mut app,
        "the JavaScript game did not reload the image",
        |app| version(app, handle) > initial,
    );
    assert!(!root.join(phi_engine::NAMES_FILE).exists());
}

#[derive(Clone, Default)]
struct Events(std::sync::Arc<std::sync::Mutex<Vec<String>>>);

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Events {
    fn on_event(&self, event: &tracing::Event<'_>, _: tracing_subscriber::layer::Context<'_, S>) {
        struct Fields(Vec<String>);
        impl tracing::field::Visit for Fields {
            fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
                self.0.push(format!("{}={value:?}", field.name()));
            }
        }
        let mut fields = Fields(Vec::new());
        event.record(&mut fields);
        self.0.lock().unwrap().push(fields.0.join(" "));
    }
}

impl Events {
    fn count(&self, path: &str, message: &str) -> usize {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter(|event| event.contains(path) && event.contains(message))
            .count()
    }
}

#[test]
fn a_failed_reload_preserves_the_data_and_reports_the_path_until_a_good_save() {
    use phi_asset::LoadState;
    use tracing_subscriber::layer::SubscriberExt;

    let project = project();
    let file = project.path().join(IMAGE);
    fs::write(&file, RED).unwrap();
    let mut app = start(project.path());
    let handle = load::<Image>(&mut app, IMAGE);
    let initial = server(&app).assets::<Image>();
    let old_data = initial.get(handle).unwrap().clone();
    let old_version = initial.version(handle).unwrap();
    let events = Events::default();
    let subscriber = tracing_subscriber::registry().with(events.clone());

    tracing::subscriber::with_default(subscriber, || {
        save(&file, b"not an image");
        wait_for(&mut app, "a bad PNG reload did not report failure", |app| {
            matches!(server(app).handle_state(handle), Some(LoadState::Failed(_)))
        });
    });
    assert!(events.count(IMAGE, "error=") > 0);
    let failed = server(&app).assets::<Image>();
    assert_eq!(failed.version(handle), Some(old_version));
    assert!(std::sync::Arc::ptr_eq(
        failed.get(handle).unwrap(),
        &old_data
    ));

    save(&file, BLUE);
    wait_for(&mut app, "a good save did not recover the image", |app| {
        matches!(server(app).handle_state(handle), Some(LoadState::Ready))
            && version(app, handle) > old_version
    });
    assert_eq!(&old_data.mips().unwrap()[0][..4], &[240, 20, 30, 255]);
    let current = server(&app).assets::<Image>();
    assert_eq!(
        &current.get(handle).unwrap().mips().unwrap()[0][..4],
        &[30, 60, 230, 255]
    );
}

const MODEL: &str = "assets/models/hero.gltf";
const BUFFER: &str = "assets/models/mesh.bin";
const MESH: &str = "assets/models/hero.gltf#Mesh0/Primitive0";
const MODEL_SCENE: &str = "assets/models/hero.gltf#Scene0";

fn model_file(translation: f32) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "asset": { "version": "2.0" },
        "buffers": [{ "uri": "mesh.bin", "byteLength": 36 }],
        "bufferViews": [{ "buffer": 0, "byteOffset": 0, "byteLength": 36, "target": 34962 }],
        "accessors": [{
            "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
            "min": [0, 0, 0], "max": [1, 1, 0]
        }],
        "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
        "images": [{ "uri": "../images/nested/hero.png" }],
        "nodes": [{ "mesh": 0, "translation": [translation, 0, 0] }],
        "scenes": [{ "nodes": [0] }],
        "scene": 0
    }))
    .unwrap()
}

fn vertices(x: f32) -> Vec<u8> {
    [0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, x, 1.0, 0.0]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect()
}

fn model_project() -> tempfile::TempDir {
    let project = project();
    let root = project.path();
    fs::create_dir_all(root.join("assets/models")).unwrap();
    fs::write(root.join(IMAGE), RED).unwrap();
    fs::write(root.join(BUFFER), vertices(0.0)).unwrap();
    fs::write(root.join(MODEL), model_file(0.0)).unwrap();
    project
}

#[test]
fn a_gltf_buffer_or_image_save_reloads_the_model_and_its_mesh_and_scene_labels() {
    use phi_scene::{Mesh, Model};

    let project = model_project();
    let root = project.path();
    let mut app = start(root);
    let mesh = load::<Mesh>(&mut app, MESH);
    let model = load::<Model>(&mut app, MODEL);
    let scene = load::<Model>(&mut app, MODEL_SCENE);
    let first_mesh = server(&app).assets::<Mesh>();
    let initial = (
        version(&app, mesh),
        version(&app, model),
        version(&app, scene),
    );

    save(&root.join(BUFFER), &vertices(0.5));
    wait_for(
        &mut app,
        "the buffer save did not reload all model parts",
        |app| {
            version(app, mesh) > initial.0
                && version(app, model) > initial.1
                && version(app, scene) > initial.2
        },
    );
    assert_eq!(first_mesh.get(mesh).unwrap().positions[2][0], 0.0);
    assert_eq!(
        server(&app).assets::<Mesh>().get(mesh).unwrap().positions[2][0],
        0.5
    );
    let second = (
        version(&app, mesh),
        version(&app, model),
        version(&app, scene),
    );
    save(&root.join(IMAGE), BLUE);
    wait_for(
        &mut app,
        "the image dependency did not reload the glTF",
        |app| {
            version(app, mesh) > second.0
                && version(app, model) > second.1
                && version(app, scene) > second.2
        },
    );
    assert_eq!(server(&app).path(mesh).unwrap().to_string(), MESH);
}

#[test]
fn a_saved_model_has_new_node_data_and_reports_the_next_scene_load_once() {
    use phi_scene::Model;
    use tracing_subscriber::layer::SubscriberExt;

    let project = model_project();
    let file = project.path().join(MODEL);
    let mut app = start(project.path());
    let handle = load::<Model>(&mut app, MODEL);
    let old = server(&app).assets::<Model>();
    let initial = old.version(handle).unwrap();
    let events = Events::default();
    let subscriber = tracing_subscriber::registry().with(events.clone());

    tracing::subscriber::with_default(subscriber, || {
        save(&file, &model_file(2.0));
        wait_for(&mut app, "the model file did not reload", |app| {
            version(app, handle) > initial
        });
        assert_eq!(
            server(&app).assets::<Model>().get(handle).unwrap().nodes()[0]
                .transform
                .position
                .x,
            2.0
        );
        assert_eq!(events.count(MODEL, "next scene load"), 1);
        let current = version(&app, handle);
        save(&file, &model_file(3.0));
        wait_for(&mut app, "the second model save did not reload", |app| {
            version(app, handle) > current
        });
        assert_eq!(
            server(&app).assets::<Model>().get(handle).unwrap().nodes()[0]
                .transform
                .position
                .x,
            3.0
        );
        assert_eq!(events.count(MODEL, "next scene load"), 1);
    });
    assert_eq!(
        old.get(handle).unwrap().nodes()[0].transform.position.x,
        0.0
    );
}

#[test]
fn a_sound_save_replaces_the_decoded_data_and_preserves_an_old_sound_view() {
    use phi_audio::Sound;

    const PATH: &str = "assets/sounds/step.wav";
    const QUIET: &[u8] = include_bytes!("fixtures/asset_reload/quiet.wav");
    const LOUD: &[u8] = include_bytes!("fixtures/asset_reload/loud.wav");
    let project = project();
    let root = project.path();
    fs::create_dir_all(root.join("assets/sounds")).unwrap();
    let file = root.join(PATH);
    fs::write(&file, QUIET).unwrap();
    let mut app = start(root);
    let handle = load::<Sound>(&mut app, PATH);
    let old = server(&app).assets::<Sound>();
    let initial = old.version(handle).unwrap();

    save(&file, LOUD);
    wait_for(&mut app, "the sound file did not reload", |app| {
        version(app, handle) > initial
    });
    // quiet.wav has 16 frames and loud.wav has 32, at 8 kHz.
    assert_eq!(
        old.get(handle).unwrap().duration(),
        Duration::from_millis(2)
    );
    assert_eq!(
        server(&app)
            .assets::<Sound>()
            .get(handle)
            .unwrap()
            .duration(),
        Duration::from_millis(4)
    );
}

#[cfg(unix)]
#[test]
fn a_target_save_reloads_file_and_folder_aliases_even_after_a_missing_file() {
    use phi_asset::LoadState;
    use std::os::unix::fs::symlink;

    const ALIAS: &str = "assets/images/alias.png";
    const DIRECTORY_ALIAS: &str = "assets/images/alias-dir/hero.png";
    let project = project();
    let root = project.path();
    let file = root.join(IMAGE);
    fs::write(&file, RED).unwrap();
    symlink("nested/hero.png", root.join(ALIAS)).unwrap();
    symlink("nested", root.join("assets/images/alias-dir")).unwrap();
    let mut app = start(root);
    let handles = [
        load::<Image>(&mut app, IMAGE),
        load::<Image>(&mut app, ALIAS),
        load::<Image>(&mut app, DIRECTORY_ALIAS),
    ];
    let initial = handles.map(|handle| version(&app, handle));

    save(&file, BLUE);
    wait_for(
        &mut app,
        "the changed target did not reload its aliases",
        |app| {
            handles
                .iter()
                .zip(initial)
                .all(|(&handle, before)| version(app, handle) > before)
        },
    );
    let reloaded = handles.map(|handle| version(&app, handle));

    fs::remove_file(&file).unwrap();
    wait_for(
        &mut app,
        "the missing target did not fail each alias",
        |app| {
            handles.iter().all(|&handle| {
                matches!(server(app).handle_state(handle), Some(LoadState::Failed(_)))
            })
        },
    );
    assert_eq!(handles.map(|handle| version(&app, handle)), reloaded);

    fs::write(&file, RED).unwrap();
    wait_for(
        &mut app,
        "the restored target did not reload its aliases",
        |app| {
            handles.iter().zip(reloaded).all(|(&handle, before)| {
                version(app, handle) > before
                    && matches!(server(app).handle_state(handle), Some(LoadState::Ready))
            })
        },
    );
}

#[test]
fn replacing_an_asset_subfolder_reloads_its_files() {
    let project = project();
    let root = project.path();
    let file = root.join(IMAGE);
    fs::write(&file, RED).unwrap();
    let mut app = start(root);
    let handle = load::<Image>(&mut app, IMAGE);
    let initial = version(&app, handle);
    let replacement = root.join("replacement");
    fs::create_dir_all(&replacement).unwrap();
    fs::write(replacement.join("hero.png"), BLUE).unwrap();
    fs::rename(file.parent().unwrap(), root.join("old-folder")).unwrap();
    fs::rename(replacement, file.parent().unwrap()).unwrap();

    wait_for(
        &mut app,
        "the replaced folder did not reload its image",
        |app| version(app, handle) > initial,
    );
    let current = version(&app, handle);
    save(&file, RED);
    wait_for(&mut app, "the new folder is not watched", |app| {
        version(app, handle) > current
    });
}

#[path = "asset_hot_reload/recovery.rs"]
mod recovery;
