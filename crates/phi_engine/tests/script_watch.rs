//! Tests that a running project loads its scripts again after a change to a script file.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use phi_core::App;
use phi_engine::{LoadedProject, MANIFEST_FILE};
use phi_script::{ScriptRuntime, SoundPaths};

const FRAME: f32 = 1.0 / 60.0;

/// A script that the SDK runtime can step, with the given lines after the runtime import.
fn script(body: &str) -> String {
    let runtime = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../sdk/runtime/runtime.ts")
        .canonicalize()
        .expect("the SDK runtime");
    format!("import {:?};\n{body}\n", runtime.display().to_string())
}

fn project(scripts_entry: &str) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    fs::create_dir_all(path.join("scenes")).unwrap();
    fs::write(
        path.join(MANIFEST_FILE),
        format!(
            "[project]\nname = \"Script watch\"\nentry_scene = \"scenes/main.scn\"\nscripts_entry = \"{scripts_entry}\"\n"
        ),
    )
    .unwrap();
    fs::write(
        path.join("scenes/main.scn"),
        "{\"version\":1,\"entities\":[]}",
    )
    .unwrap();
    folder
}

/// A project whose entry imports a module in a subfolder.
fn project_with_module() -> tempfile::TempDir {
    let project = project("scripts/index.ts");
    let scripts = project.path().join("scripts");
    fs::create_dir_all(scripts.join("lib")).unwrap();
    fs::write(scripts.join("lib/value.ts"), "export const value = 1;").unwrap();
    fs::write(
        scripts.join("index.ts"),
        script("import { value } from './lib/value';\nglobalThis.__value = value;"),
    )
    .unwrap();
    project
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

fn runtime(app: &App) -> &ScriptRuntime {
    app.world.get_resource::<ScriptRuntime>().unwrap()
}

fn loads(app: &App) -> u32 {
    runtime(app).reload_count
}

fn wait_for(app: &mut App, description: &str, mut ready: impl FnMut(&App) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !ready(app) {
        assert!(Instant::now() < deadline, "{description}");
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn wait_for_load(app: &mut App, after: u32) {
    wait_for(app, "no script load arrived", |app| loads(app) > after);
    assert_eq!(runtime(app).last_error(), None);
}

fn save_entry(entry: &Path, value: u32) {
    fs::write(entry, script(&format!("globalThis.__value = {value};"))).unwrap();
}

#[test]
fn loading_the_scripts_does_not_load_them_again() {
    let project = project_with_module();
    fs::create_dir(project.path().join("assets")).unwrap();
    let mut app = start(project.path());
    assert_eq!(loads(&app), 1);
    // The watch gives the events of the first load before the event of this later file.
    fs::write(project.path().join("assets/marker.ogg"), "").unwrap();
    wait_for(&mut app, "no marker event arrived", |app| {
        app.world
            .get_resource::<SoundPaths>()
            .is_some_and(|sounds| sounds.contains("assets/marker.ogg"))
    });
    // The script runtime reads a change one frame after the watch records it.
    app.step_frames(1, FRAME);
    assert_eq!(loads(&app), 1);
    assert_eq!(runtime(&app).last_error(), None);
}

#[test]
fn a_replaced_module_reloads_and_a_failed_bundle_waits_for_a_fix() {
    let project = project_with_module();
    let mut app = start(project.path());
    let module = project.path().join("scripts/lib/value.ts");
    let replacement = project.path().join("scripts/lib/save.tmp");
    fs::write(&replacement, "export const value = ;").unwrap();
    fs::rename(replacement, &module).unwrap();
    wait_for(&mut app, "no failed bundle arrived", |app| {
        runtime(app).last_error().is_some()
    });
    assert_eq!(loads(&app), 1);
    fs::write(module, "export const value = 2;").unwrap();
    wait_for_load(&mut app, 1);
}

#[test]
fn new_renamed_and_deleted_modules_reload_the_scripts() {
    let project = project_with_module();
    let mut app = start(project.path());
    let lib = project.path().join("scripts/lib");
    fs::write(lib.join("extra.js"), "export const extra = 1;").unwrap();
    wait_for_load(&mut app, 1);
    fs::rename(lib.join("extra.js"), lib.join("other.ts")).unwrap();
    wait_for_load(&mut app, 2);
    fs::remove_file(lib.join("other.ts")).unwrap();
    wait_for_load(&mut app, 3);
}

#[test]
fn edits_to_a_module_entry_reload_the_scripts() {
    let project = project("scripts/entry.mjs");
    let entry = project.path().join("scripts/entry.mjs");
    fs::create_dir(project.path().join("scripts")).unwrap();
    save_entry(&entry, 1);
    let mut app = start(project.path());
    assert_eq!(loads(&app), 1);
    save_entry(&entry, 2);
    wait_for_load(&mut app, 1);
}

#[test]
fn a_project_without_scripts_loads_its_first_script_when_the_folder_appears() {
    let project = project("scripts/index.js");
    let mut app = start(project.path());
    assert_eq!(loads(&app), 0);
    let folder = project.path().join("scripts");
    fs::create_dir(&folder).unwrap();
    save_entry(&folder.join("index.js"), 1);
    wait_for_load(&mut app, 0);
}

#[cfg(unix)]
#[test]
fn saving_the_target_of_a_linked_entry_reloads_the_scripts() {
    let project = project("scripts/index.ts");
    let shared = project.path().join("shared");
    fs::create_dir(project.path().join("scripts")).unwrap();
    fs::create_dir(&shared).unwrap();
    let target = shared.join("main.ts");
    save_entry(&target, 1);
    std::os::unix::fs::symlink("../shared/main.ts", project.path().join("scripts/index.ts"))
        .unwrap();
    let mut app = start(project.path());
    assert_eq!(loads(&app), 1);
    save_entry(&target, 2);
    wait_for_load(&mut app, 1);
}

#[cfg(unix)]
#[test]
fn a_linked_entry_loads_when_its_target_appears() {
    let project = project("scripts/index.ts");
    fs::create_dir(project.path().join("scripts")).unwrap();
    let shared = tempfile::tempdir().unwrap();
    let target = shared.path().join("main.ts");
    std::os::unix::fs::symlink(&target, project.path().join("scripts/index.ts")).unwrap();
    let mut app = start(project.path());
    assert_eq!(loads(&app), 0);
    save_entry(&target, 1);
    wait_for_load(&mut app, 0);
}

#[cfg(unix)]
#[test]
fn a_relative_link_loads_when_the_target_folder_appears() {
    let project = project("scripts/index.ts");
    fs::create_dir(project.path().join("scripts")).unwrap();
    std::os::unix::fs::symlink(
        "../shared/src/main.ts",
        project.path().join("scripts/index.ts"),
    )
    .unwrap();
    let mut app = start(project.path());
    assert_eq!(loads(&app), 0);
    let shared: PathBuf = project.path().join("shared/src");
    fs::create_dir_all(&shared).unwrap();
    save_entry(&shared.join("main.ts"), 1);
    wait_for_load(&mut app, 0);
}

#[cfg(target_os = "linux")]
#[test]
fn the_script_watch_survives_a_parent_without_read_permission() {
    use std::os::unix::fs::PermissionsExt;

    let project = project("game/scripts/index.js");
    let parent = project.path().join("game");
    let folder = parent.join("scripts");
    fs::create_dir_all(&folder).unwrap();
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o111)).unwrap();
    let mut app = start(project.path());
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(loads(&app), 0);
    save_entry(&folder.join("index.js"), 1);
    wait_for_load(&mut app, 0);
}

#[cfg(target_os = "linux")]
#[test]
fn idle_frames_do_not_open_the_script_folder() {
    use notify_debouncer_mini::notify::{
        Config, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher,
    };

    let project = project_with_module();
    let folder = project.path().join("scripts");
    let mut app = start(project.path());
    let (sender, opens) = std::sync::mpsc::channel();
    let config = Config::default().with_event_kinds(EventKindMask::ACCESS_OPEN);
    let mut observer = RecommendedWatcher::new(sender, config).unwrap();
    observer
        .watch(&folder, RecursiveMode::NonRecursive)
        .unwrap();
    app.step_frames(10, FRAME);
    // The first open must be this marker. A folder scan opens the folder first.
    let marker = folder.join("index.ts");
    fs::File::open(&marker).unwrap();
    let first = opens.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
    assert_eq!(first.paths, [marker]);
}
