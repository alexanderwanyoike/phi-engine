//! Tests the local files that Phi makes in a project.

use std::fs;
use std::path::{Path, PathBuf};

use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher, RpcSession, RpcTcpServer};
use phi_scene::ScenePlugin;
use serde_json::{json, Value};

fn server() -> RpcTcpServer {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    RpcTcpServer::start(RpcDispatcher::new(64, 64, ProjectFolder::new(folder))).unwrap()
}

/// Makes an empty project folder for one test.
fn project(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("project_files")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_the_session_file() {
    use std::os::unix::fs::PermissionsExt;

    let project = project("private_session");
    let server = server();
    // The second save must not keep the permissions of an old file.
    for _ in 0..2 {
        server.session().save(&project).unwrap();
        let file = project.join(".phi/rpc.json");
        let mode = fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    }
    let loaded = RpcSession::load(&project).unwrap();
    assert_eq!(loaded.addr, server.session().addr);
}

#[test]
fn git_ignores_the_files_that_phi_makes() {
    let project = project("git_ignore");
    let server = server();
    server.session().save(&project).unwrap();
    let rules = fs::read_to_string(project.join(".phi/.gitignore")).unwrap_or_default();
    assert_eq!(rules, "*\n");
}

#[cfg(unix)]
#[test]
fn phi_does_not_write_through_a_symbolic_link_to_a_different_folder() {
    let outside = project("link_target");
    let project = project("linked_folder");
    std::os::unix::fs::symlink(&outside, project.join(".phi")).unwrap();
    let server = server();
    assert!(server.session().save(&project).is_err());
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
}

fn capture(project: &Path, params: Value) -> Result<Value, String> {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let mut dispatcher = RpcDispatcher::new(64, 64, ProjectFolder::new(project));
    dispatcher.dispatch(&mut app, "render.capture", params)
}

#[test]
fn a_capture_does_not_go_to_a_path_outside_the_project() {
    let outside = project("capture_target").join("escape.png");
    let project = project("capture_path");
    let result = capture(&project, json!({ "output_path": outside }));
    assert!(!outside.exists(), "{result:?}");
}

#[test]
fn a_capture_name_cannot_leave_the_project_folder() {
    let outside = project("capture_name_target");
    let project = project("capture_name");
    let escape = outside.join("escape.png");
    for name in [
        "../../../capture_name_target/escape.png",
        escape.to_str().unwrap(),
        "folder/escape.png",
        "escape.txt",
        ".hidden.png",
    ] {
        assert!(
            capture(&project, json!({ "file_name": name })).is_err(),
            "{name}"
        );
    }
    assert!(!escape.exists());
}

#[cfg(unix)]
#[test]
fn a_capture_replaces_a_symbolic_link_and_not_its_target() {
    let target = project("capture_link_target").join("target.png");
    fs::write(&target, "keep").unwrap();
    let project = project("capture_link");
    let captures = project.join(".phi/captures");
    fs::create_dir_all(&captures).unwrap();
    std::os::unix::fs::symlink(&target, captures.join("frame.png")).unwrap();

    let result = capture(&project, json!({ "file_name": "frame.png" })).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "keep");
    let saved = captures.join("frame.png");
    assert!(fs::symlink_metadata(&saved).unwrap().is_file());
    assert_eq!(result["saved_path"], json!(saved));
}

#[cfg(unix)]
#[test]
fn phi_does_not_write_through_a_link_in_the_data_folder() {
    let target = project("ignore_link_target").join("victim.txt");
    fs::write(&target, "keep").unwrap();
    let project = project("ignore_link");
    fs::create_dir_all(project.join(".phi")).unwrap();
    std::os::unix::fs::symlink(&target, project.join(".phi/.gitignore")).unwrap();
    server().session().save(&project).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "keep");
    assert_eq!(
        fs::read_to_string(project.join(".phi/.gitignore")).unwrap(),
        "*\n"
    );
}

fn load_scene(project: &Path, path: &Path) -> Result<Value, String> {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let mut dispatcher = RpcDispatcher::new(64, 64, ProjectFolder::new(project));
    dispatcher.dispatch(&mut app, "scene.load", json!({ "path": path }))
}

#[test]
fn scene_load_does_not_read_a_file_outside_the_project() {
    let secret = project("scene_target").join("secret.scn");
    fs::write(&secret, r#"{"version":"SECRET-VALUE"}"#).unwrap();
    let project = project("scene_outside");
    let error = load_scene(&project, &secret).unwrap_err();
    assert!(!error.contains("SECRET-VALUE"), "{error}");
}

#[cfg(unix)]
#[test]
fn scene_load_does_not_wait_for_a_special_file() {
    let project = project("scene_fifo");
    let fifo = project.join("scene.scn");
    let made = std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap();
    assert!(made.success());
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || sender.send(load_scene(&project, &fifo)));
    let result = receiver
        .recv_timeout(std::time::Duration::from_secs(2))
        .expect("scene.load waited for the special file");
    assert!(result.is_err());
}

#[test]
fn scene_load_reads_a_scene_in_the_project() {
    let project = project("scene_inside");
    fs::create_dir_all(project.join("scenes")).unwrap();
    fs::write(
        project.join("scenes/extra.scn"),
        r#"{"entities":[{"name":"Extra"}]}"#,
    )
    .unwrap();
    let result = load_scene(&project, Path::new("scenes/extra.scn")).unwrap();
    assert_eq!(result["loaded_entities"], 1);
}

#[test]
fn scene_load_of_a_scene_file_with_the_old_extension_says_to_rename_it() {
    let project = project("scene_old_extension");
    fs::create_dir_all(project.join("scenes")).unwrap();
    fs::write(
        project.join("scenes/extra.scene.json"),
        r#"{"entities":[]}"#,
    )
    .unwrap();

    let error = load_scene(&project, Path::new("scenes/extra.scene.json")).unwrap_err();

    assert!(error.contains("Rename it to scenes/extra.scn"), "{error}");
}

#[test]
fn scene_load_reads_only_a_scn_file() {
    let project = project("scene_other_extension");
    fs::create_dir_all(project.join("scenes")).unwrap();
    fs::write(project.join("scenes/extra.json"), r#"{"entities":[]}"#).unwrap();

    let error = load_scene(&project, Path::new("scenes/extra.json")).unwrap_err();

    assert!(error.contains("not a scene file"), "{error}");
}

#[test]
fn a_capture_name_cannot_be_a_windows_device() {
    let project = project("capture_device");
    for name in [
        "CON.png", "nul.png", "Com1.png", "LPT9.png", "aux.png", "prn.png", "COM0.png", "lpt0.png",
    ] {
        assert!(
            capture(&project, json!({ "file_name": name })).is_err(),
            "{name}"
        );
    }
}

/// Returns the same path, relative to the folder where the tests run.
fn relative_to_current_dir(path: &Path) -> PathBuf {
    let current = std::env::current_dir().unwrap();
    let common = current
        .ancestors()
        .find(|folder| path.starts_with(folder))
        .unwrap();
    let up = current.strip_prefix(common).unwrap().components().count();
    std::iter::repeat_n("..", up)
        .collect::<PathBuf>()
        .join(path.strip_prefix(common).unwrap())
}

#[test]
fn a_capture_gives_an_absolute_path() {
    let project = relative_to_current_dir(&project("capture_absolute"));
    let result = capture(&project, json!({ "file_name": "frame.png" })).unwrap();
    let saved = PathBuf::from(result["saved_path"].as_str().unwrap());
    assert!(saved.is_absolute(), "{}", saved.display());
    assert!(saved.is_file());
}

#[cfg(unix)]
#[test]
fn a_capture_does_not_write_through_a_link_that_appears_during_the_capture() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let victim = project("capture_race_target").join("victim.txt");
    fs::write(&victim, "keep").unwrap();
    let project = project("capture_race");
    let link = project.join(".phi/captures/race.png");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let attacker = {
        let (stop, victim, link) = (Arc::clone(&stop), victim.clone(), link.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                let _ = fs::remove_file(&link);
                let _ = std::os::unix::fs::symlink(&victim, &link);
            }
        })
    };
    for _ in 0..20 {
        let _ = capture(&project, json!({ "file_name": "race.png" }));
    }
    stop.store(true, Ordering::SeqCst);
    attacker.join().unwrap();
    assert_eq!(fs::read(&victim).unwrap(), b"keep");
}

#[test]
fn a_capture_needs_no_parameters() {
    let project = project("capture_no_parameters");
    let result = capture(&project, Value::Null).unwrap();
    assert!(result["saved_path"]
        .as_str()
        .unwrap()
        .ends_with("viewport.png"));
}

#[cfg(unix)]
#[test]
fn scene_load_gives_one_error_for_links_to_outside_files() {
    let outside = project("scene_link_target");
    fs::write(outside.join("exists.scn"), "{}").unwrap();
    let project = project("scene_link");
    std::os::unix::fs::symlink(outside.join("exists.scn"), project.join("a.scn")).unwrap();
    std::os::unix::fs::symlink(outside.join("missing.scn"), project.join("b.scn")).unwrap();
    let existing = load_scene(&project, Path::new("a.scn")).unwrap_err();
    let missing = load_scene(&project, Path::new("b.scn")).unwrap_err();
    assert_eq!(
        existing.replace("a.scn", "x"),
        missing.replace("b.scn", "x")
    );
}

#[test]
fn a_game_removes_only_its_own_session_file() {
    let project = project("own_session");
    let first = server();
    let second = server();
    first.session().save(&project).unwrap();
    second.session().save(&project).unwrap();
    first.session().remove_from(&project).unwrap();
    let saved = RpcSession::load(&project).expect("the second session file stays");
    assert_eq!(saved.addr, second.session().addr);
}

#[cfg(unix)]
#[test]
fn the_lock_file_is_private_when_it_exists_first() {
    use std::os::unix::fs::PermissionsExt;

    let project = project("lock_mode");
    fs::create_dir_all(project.join(".phi")).unwrap();
    let lock = project.join(".phi/rpc.lock");
    fs::write(&lock, "").unwrap();
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
    let _held = phi_rpc::GameLock::acquire(&project).unwrap();
    let mode = fs::metadata(&lock).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn scene_load_names_the_file_and_entity_of_an_unknown_view_layer() {
    let project = project("scene_view_layer");
    fs::create_dir_all(project.join("scenes")).unwrap();
    let path = "scenes/extra.scn";
    for node in [
        json!({"name":"Bad layer", "view_layer":"missing"}),
        json!({"name":"Bad layer", "model":"assets/absent.glb", "view_layer":"missing"}),
    ] {
        fs::write(
            project.join(path),
            json!({"version":19, "entities":[node]}).to_string(),
        )
        .unwrap();
        let mut app = App::new();
        app.world
            .insert_resource(phi_scene::ViewLayerNames::new(vec!["portal".to_owned()]).unwrap());
        let old = app.world.spawn();
        let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(&project));
        let error = rpc
            .dispatch(&mut app, "scene.load", json!({"path":path}))
            .unwrap_err();
        for word in [path, "Bad layer", "missing", "default", "portal"] {
            assert!(error.contains(word), "{word:?} missing in {error}");
        }
        assert_eq!(app.world.entities(), [old]);
    }
}
