//! Tests that `phi run` keeps phi-names.d.ts current: the load writes the file, and the running
//! game writes it again after a change to phi.toml or to the scene folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use phi_core::App;
use phi_engine::{write_names_file, LoadedProject, MANIFEST_FILE, NAMES_FILE};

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

/// Moves the modified time of a file or folder one second later. The clock of the file system
/// can give two changes in a short time the same modified time.
fn mark_changed(path: &Path) {
    let file = fs::File::open(path).expect("the changed path");
    let modified = file
        .metadata()
        .and_then(|metadata| metadata.modified())
        .expect("a modified time");
    file.set_modified(modified + Duration::from_secs(1))
        .expect("a later modified time");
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
fn the_running_game_writes_the_names_file_again_after_a_change() {
    let project = project("change");
    write_names_file(&project).expect("the first names file");
    let mut app = start(&project);

    let manifest = project.join(MANIFEST_FILE);
    fs::write(
        &manifest,
        format!("{MANIFEST}\n[input.actions]\ndash = [{{ device = \"key\", code = \"Shift\" }}]\n"),
    )
    .expect("a new action in phi.toml");
    mark_changed(&manifest);
    app.step_frames(1, FRAME);
    let text = names(&project);
    assert!(text.contains("| \"dash\""), "{text}");

    fs::write(project.join("scenes/second.scn"), SCENE).expect("a new scene");
    mark_changed(&project.join("scenes"));
    app.step_frames(1, FRAME);
    let text = names(&project);
    assert!(text.contains("| \"scenes/second.scn\""), "{text}");
}

#[test]
fn a_broken_phi_toml_keeps_the_old_names_file() {
    let project = project("broken");
    let mut app = start(&project);
    let old = names(&project);

    let manifest = project.join(MANIFEST_FILE);
    fs::write(&manifest, "[project\nname = ").expect("a broken phi.toml");
    mark_changed(&manifest);
    app.step_frames(2, FRAME);

    assert_eq!(names(&project), old);
}
