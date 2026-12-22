//! Tests that `phi run` keeps phi-names.d.ts current: the load writes the file, and the running
//! game writes it again after a change to phi.toml or to the scene folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use phi_core::App;
use phi_engine::{write_names_file, LoadedProject, MANIFEST_FILE, NAMES_FILE};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::Layer;

const FRAME: f32 = 1.0 / 60.0;
const MANIFEST: &str = "[project]\nname = \"Names\"\nentry_scene = \"scenes/main.scn\"\nscripts_entry = \"scripts/index.ts\"\n";
const SCENE: &str = r#"{ "version": 1, "entities": [] }"#;

/// A new project folder with a phi.toml and one scene. It has no scripts, so the test needs no
/// script bundle.
fn project(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("names_watch")
        .join(test);
    match fs::remove_dir_all(&folder) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            panic!("cannot clear {}: {err}", folder.display())
        }
        _ => {}
    }
    fs::create_dir_all(folder.join("scenes")).expect("the scene folder");
    fs::write(folder.join(MANIFEST_FILE), MANIFEST).expect("phi.toml");
    fs::write(folder.join("scenes/main.scn"), SCENE).expect("the entry scene");
    folder
}

fn start(project: &Path) -> App {
    let mut app = LoadedProject::load(project)
        .expect("the project loads")
        .build_app(true)
        .expect("the scene loads");
    app.startup();
    app.step_frames(1, FRAME);
    app
}

fn names(project: &Path) -> String {
    fs::read_to_string(project.join(NAMES_FILE)).expect("the names file")
}

fn wait_for_names(app: &mut App, project: &Path, name: &str) -> String {
    wait_for_text(app, project, &format!("| \"{name}\""))
}

/// Steps the game until the names file has `line`. The file watch sends its events from another
/// thread, so the test waits for 5 seconds at most.
fn wait_for_text(app: &mut App, project: &Path, line: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.step_frames(1, FRAME);
        let text = names(project);
        if text.contains(line) {
            return text;
        }
        assert!(Instant::now() < deadline, "{line} is missing from {text}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_load_writes_the_names_file() {
    let project = project("load");

    LoadedProject::load(&project).expect("the project loads");

    let text = names(&project);
    assert!(text.contains("| \"ui_accept\""), "{text}");
    assert!(text.contains("| \"scenes/main.scn\""), "{text}");
}

#[test]
fn a_javascript_game_runs_without_a_names_file() {
    let project = project("javascript");
    fs::write(
        project.join(MANIFEST_FILE),
        MANIFEST.replace("scripts/index.ts", "scripts/index.js"),
    )
    .expect("a JavaScript entry");
    start(&project);
    assert!(!project.join(NAMES_FILE).exists());
}

#[test]
fn a_javascript_game_refreshes_sound_paths_without_a_names_file() {
    let project = project("javascript_assets");
    fs::write(
        project.join(MANIFEST_FILE),
        MANIFEST.replace("scripts/index.ts", "scripts/index.js"),
    )
    .expect("a JavaScript entry");
    let mut app = start(&project);
    let path = "assets/sounds/jump.wav";
    assert!(!app
        .world
        .get_resource::<phi_script::SoundPaths>()
        .unwrap()
        .contains(path));
    fs::create_dir_all(project.join("assets/sounds")).unwrap();
    fs::write(project.join(path), []).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !app
        .world
        .get_resource::<phi_script::SoundPaths>()
        .unwrap()
        .contains(path)
    {
        app.step_frames(1, FRAME);
        assert!(
            Instant::now() < deadline,
            "the sound inventory did not refresh"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!project.join(NAMES_FILE).exists());
}

#[test]
fn a_save_between_load_and_watch_updates_the_names_and_scene_watch() {
    let project = project("startup_save");
    let loaded = LoadedProject::load(&project).expect("the project loads");
    fs::create_dir_all(project.join("new")).expect("the new scene folder");
    fs::write(project.join("new/main.scn"), SCENE).expect("the new entry scene");
    fs::write(
        project.join(MANIFEST_FILE),
        MANIFEST.replace("scenes/main.scn", "new/main.scn"),
    )
    .expect("an editor save before the watch starts");

    let mut app = loaded.build_app(true).expect("the loaded scene starts");
    app.startup();
    let text = names(&project);
    assert!(text.contains("new/main.scn"), "{text}");
    assert!(!text.contains("scenes/main.scn"), "{text}");

    fs::write(project.join("new/second.scn"), SCENE).expect("another scene");
    wait_for_names(&mut app, &project, "new/second.scn");
}

#[test]
fn the_running_game_writes_the_names_file_again_after_a_change() {
    let project = project("change");
    write_names_file(&project).expect("the first names file");
    let mut app = start(&project);

    let replacement = project.join("phi.toml.new");
    fs::write(
        &replacement,
        format!("{MANIFEST}\n[input.actions]\ndash = [{{ device = \"key\", code = \"Shift\" }}]\n"),
    )
    .expect("a new action in phi.toml");
    fs::rename(replacement, project.join(MANIFEST_FILE)).expect("an atomic editor save");
    wait_for_names(&mut app, &project, "dash");

    fs::rename(
        project.join("scenes/main.scn"),
        project.join("scenes/second.scn"),
    )
    .expect("a renamed scene");
    let text = wait_for_names(&mut app, &project, "scenes/second.scn");
    assert!(!text.contains("scenes/main.scn"), "{text}");
}

#[test]
fn an_unavailable_font_does_not_block_a_name_change() {
    let project = project("missing_font");
    let mut app = start(&project);
    fs::write(
        project.join(MANIFEST_FILE),
        format!("{MANIFEST}\n[ui]\nfonts = [\"missing.ttf\"]\n[input.actions]\ndash = []\n"),
    )
    .expect("an action and a font that is not ready");
    wait_for_names(&mut app, &project, "dash");
}

#[test]
fn the_running_game_writes_a_new_font_of_phi_toml_in_the_names_file() {
    let project = project("new_font");
    let mut app = start(&project);
    // The font file is not there yet, as when a designer adds the line first.
    fs::write(
        project.join(MANIFEST_FILE),
        format!("{MANIFEST}\n[ui]\nfonts = [\"fonts/Bangers-Regular.ttf\"]\n"),
    )
    .expect("a new font in phi.toml");
    wait_for_names(&mut app, &project, "fonts/Bangers-Regular.ttf");
}

struct NamesWarnings(Arc<AtomicUsize>);

impl<S: Subscriber> Layer<S> for NamesWarnings {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let meta = event.metadata();
        if meta.level() == &Level::WARN && meta.target() == "phi_engine::names_file" {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }
}

fn wait_for_warning(app: &mut App, warnings: &AtomicUsize) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while warnings.load(Ordering::Relaxed) == 0 {
        app.step_frames(1, FRAME);
        assert!(Instant::now() < deadline, "the watcher did not warn");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(unix)]
#[test]
fn a_scene_metadata_error_preserves_the_current_declaration() {
    use std::os::unix::fs::symlink;

    let project = project("scene_metadata");
    let mut app = start(&project);
    let old = names(&project);
    let warnings = Arc::new(AtomicUsize::new(0));
    let subscriber = tracing_subscriber::registry().with(NamesWarnings(warnings.clone()));
    tracing::subscriber::with_default(subscriber, || {
        symlink("loop.scn", project.join("scenes/loop.scn")).expect("a circular scene path");
        wait_for_warning(&mut app, &warnings);
        assert_eq!(names(&project), old);
    });
}

#[test]
fn a_names_write_error_at_startup_warns_once() {
    let project = project("names_path_is_directory");
    fs::create_dir(project.join(NAMES_FILE)).expect("a directory at the names file path");
    let warnings = Arc::new(AtomicUsize::new(0));
    let subscriber = tracing_subscriber::registry().with(NamesWarnings(warnings.clone()));
    tracing::subscriber::with_default(subscriber, || {
        start(&project);
    });
    assert_eq!(warnings.load(Ordering::Relaxed), 1);
}

#[test]
fn a_bad_scene_file_warns_once_and_keeps_the_last_names_file() {
    let project = project("bad_scene");
    let mut app = start(&project);
    let old = names(&project);

    let scene = project.join("scenes/broken.scn");
    let warnings = Arc::new(AtomicUsize::new(0));
    let subscriber = tracing_subscriber::registry().with(NamesWarnings(warnings.clone()));
    tracing::subscriber::with_default(subscriber, || {
        fs::write(&scene, r#"{ "version": 23, "entities": [{ "model": 3 }] }"#)
            .expect("a bad scene save");
        wait_for_warning(&mut app, &warnings);
        fs::write(project.join("scenes/main.scn"), SCENE).expect("another save");
        let deadline = Instant::now() + Duration::from_millis(250);
        while Instant::now() < deadline {
            app.step_frames(1, FRAME);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(warnings.load(Ordering::Relaxed), 1);
        assert_eq!(names(&project), old);
    });

    fs::write(&scene, SCENE).expect("a fixed scene");
    wait_for_names(&mut app, &project, "scenes/broken.scn");
}

#[test]
fn a_broken_phi_toml_keeps_the_old_names_file() {
    let project = project("broken");
    write_names_file(&project).expect("the first names file");
    let mut app = start(&project);
    let old = names(&project);

    let manifest = project.join(MANIFEST_FILE);
    let warnings = Arc::new(AtomicUsize::new(0));
    let subscriber = tracing_subscriber::registry().with(NamesWarnings(warnings.clone()));
    tracing::subscriber::with_default(subscriber, || {
        fs::write(&manifest, "[project\nname = ").expect("a broken phi.toml");
        wait_for_warning(&mut app, &warnings);
        fs::write(project.join("scenes/another.scn"), SCENE).expect("a scene save");
        let deadline = Instant::now() + Duration::from_millis(250);
        while Instant::now() < deadline {
            app.step_frames(1, FRAME);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(warnings.load(Ordering::Relaxed), 1);
        assert_eq!(names(&project), old);
    });

    fs::create_dir_all(project.join("new/scenes")).expect("the new scene folder");
    fs::write(project.join("new/scenes/entry.scn"), SCENE).expect("the new entry scene");
    fs::write(
        &manifest,
        MANIFEST.replace("scenes/main.scn", "new/scenes/entry.scn"),
    )
    .expect("a repaired phi.toml with a new scene folder");
    wait_for_names(&mut app, &project, "new/scenes/entry.scn");

    fs::write(project.join("new/scenes/added.scn"), SCENE).expect("another scene");
    wait_for_names(&mut app, &project, "new/scenes/added.scn");
}

#[test]
fn the_running_game_updates_names_after_asset_changes() {
    let project = project("asset_changes");
    let mut app = start(&project);

    fs::create_dir_all(project.join("assets/sounds")).unwrap();
    fs::write(project.join("assets/sounds/first.ogg"), []).unwrap();
    wait_for_names(&mut app, &project, "assets/sounds/first.ogg");
    assert!(app
        .world
        .get_resource::<phi_script::SoundPaths>()
        .unwrap()
        .contains("assets/sounds/first.ogg"));

    fs::create_dir_all(project.join("assets/sounds/footsteps")).unwrap();
    let new = project.join("assets/sounds/footsteps/step.wav");
    fs::write(&new, []).unwrap();
    wait_for_names(&mut app, &project, "assets/sounds/footsteps/step.wav");

    let replacement = project.join("assets/sounds/footsteps/run.wav");
    fs::rename(new, &replacement).unwrap();
    let text = wait_for_names(&mut app, &project, "assets/sounds/footsteps/run.wav");
    assert!(!text.contains("assets/sounds/footsteps/step.wav"), "{text}");

    fs::remove_dir_all(project.join("assets")).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.step_frames(1, FRAME);
        let text = names(&project);
        if text.contains("    sounds: never;") {
            break;
        }
        assert!(Instant::now() < deadline, "{text}");
        std::thread::sleep(Duration::from_millis(10));
    }

    fs::create_dir_all(project.join("assets")).unwrap();
    fs::write(project.join("assets/again.wav"), []).unwrap();
    wait_for_names(&mut app, &project, "assets/again.wav");
    let paths = app.world.get_resource::<phi_script::SoundPaths>().unwrap();
    assert!(paths.contains("assets/again.wav"));
    assert!(!paths.contains("assets/sounds/first.ogg"));
}

#[test]
fn the_running_game_updates_prefab_names_after_prefab_changes() {
    const PREFAB: &str = r#"{ "version": 8, "root": { "name": "Room" } }"#;
    let project = project("prefab_changes");
    let mut app = start(&project);

    fs::create_dir_all(project.join("prefabs")).unwrap();
    fs::write(project.join("prefabs/room.pfb"), PREFAB).unwrap();
    wait_for_names(&mut app, &project, "prefabs/room.pfb");

    fs::create_dir_all(project.join("prefabs/props")).unwrap();
    let crate_file = project.join("prefabs/props/crate.pfb");
    fs::write(&crate_file, PREFAB).unwrap();
    wait_for_names(&mut app, &project, "prefabs/props/crate.pfb");

    fs::rename(&crate_file, project.join("prefabs/props/barrel.pfb")).unwrap();
    let text = wait_for_names(&mut app, &project, "prefabs/props/barrel.pfb");
    assert!(!text.contains("prefabs/props/crate.pfb"), "{text}");

    fs::remove_file(project.join("prefabs/room.pfb")).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while names(&project).contains("prefabs/room.pfb") {
        assert!(Instant::now() < deadline, "{}", names(&project));
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[path = "../../phi_scene/tests/gltf_fixture/clip_name_model.rs"]
mod clip_name_model;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;

fn model_bytes(name: &str) -> Vec<u8> {
    let (root, bytes) = clip_name_model::model_with_clip_names(&[Some(name)]);
    glb::glb(root, bytes)
}

#[test]
fn changing_an_existing_model_updates_its_bone_names() {
    let project = project("bone_names");
    fs::create_dir_all(project.join("assets/models")).unwrap();
    let file = project.join("assets/models/actor.glb");
    fs::write(&file, model_bytes("Idle")).unwrap();
    let mut app = start(&project);
    let bones = r#"    bones: {
      "assets/models/actor.glb": "Armature" | "Root" | "Tip";
    };"#;
    assert!(names(&project).contains(bones), "{}", names(&project));
    let (mut root, bytes) = clip_name_model::model_with_clip_names(&[Some("Idle")]);
    root["nodes"][2]["name"] = serde_json::json!("Hips");
    fs::write(&file, glb::glb(root, bytes)).unwrap();
    wait_for_text(
        &mut app,
        &project,
        r#""assets/models/actor.glb": "Armature" | "Hips" | "Tip";"#,
    );
}

#[test]
fn changing_an_existing_model_updates_its_clip_names() {
    let project = project("clip_names");
    fs::create_dir_all(project.join("assets/models")).unwrap();
    let file = project.join("assets/models/actor.glb");
    fs::write(&file, model_bytes("Idle")).unwrap();
    let mut app = start(&project);
    assert!(names(&project).contains(r#""assets/models/actor.glb": "Idle";"#));
    fs::write(&file, model_bytes("Walk")).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.step_frames(1, FRAME);
        let text = names(&project);
        if text.contains(r#""assets/models/actor.glb": "Walk";"#) {
            assert!(!text.contains(r#""Idle""#), "{text}");
            break;
        }
        assert!(
            Instant::now() < deadline,
            "changed clip name missing from {text}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn effect(names: &[&str]) -> String {
    let emitters: Vec<_> = names
        .iter()
        .map(|name| serde_json::json!({ "name": name, "lifetime": 1 }))
        .collect();
    serde_json::json!({ "emitters": emitters }).to_string()
}

#[test]
fn saving_an_effect_with_a_new_emitter_updates_its_emitter_names() {
    let project = project("emitter_names");
    fs::create_dir_all(project.join("assets/effects")).unwrap();
    let file = project.join("assets/effects/wraith-ink.vfx");
    fs::write(&file, effect(&["plume"])).unwrap();
    let mut app = start(&project);
    let text = names(&project);
    assert!(
        text.contains(r#""assets/effects/wraith-ink.vfx": "plume";"#),
        "{text}"
    );
    fs::write(&file, effect(&["plume", "trail"])).unwrap();
    wait_for_text(
        &mut app,
        &project,
        r#""assets/effects/wraith-ink.vfx": "plume" | "trail";"#,
    );
}

#[test]
fn saving_a_material_with_a_new_kind_updates_its_material_kind() {
    let project = project("material_kinds");
    fs::create_dir_all(project.join("assets/materials")).unwrap();
    let file = project.join("assets/materials/storm-sky.mat");
    let material = |kind: &str| {
        serde_json::json!({ "kind": kind, "shader": "assets/shaders/storm-sky.wesl" }).to_string()
    };
    fs::write(&file, material("mesh")).unwrap();
    let mut app = start(&project);
    let text = names(&project);
    assert!(
        text.contains(r#""assets/materials/storm-sky.mat": "mesh";"#),
        "{text}"
    );
    fs::write(&file, material("sky")).unwrap();
    wait_for_text(
        &mut app,
        &project,
        r#""assets/materials/storm-sky.mat": "sky";"#,
    );
}

#[test]
fn a_new_cube_map_file_updates_the_cube_map_names() {
    let project = project("cube_maps");
    let mut app = start(&project);
    assert!(names(&project).contains("    cubeMaps: never;"));

    fs::create_dir_all(project.join("assets/sky")).unwrap();
    fs::write(project.join("assets/sky/storm-diffuse.ktx2"), []).unwrap();

    wait_for_names(&mut app, &project, "assets/sky/storm-diffuse.ktx2");
}
