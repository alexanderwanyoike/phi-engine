use std::{fs, path::Path, process::Command};

use phi_engine::{
    core::App,
    render::{RenderPreference, RenderSettings},
};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::json;

fn make_project(project: &Path) {
    match fs::remove_dir_all(project) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("cannot clear {}: {error}", project.display()),
    }
    fs::create_dir_all(project.join("scenes")).unwrap();
    fs::create_dir_all(project.join("scripts")).unwrap();
    fs::write(
        project.join("phi.toml"),
        "[project]\nname = 'Small screenshot'\n[window]\nwidth = 7\nheight = 32\n",
    )
    .unwrap();
    fs::write(project.join("scenes/main.scn"), r#"{"version":2}"#).unwrap();
    let scene_api = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sdk/scene/index.ts");
    let scene_api = serde_json::to_string(&scene_api).unwrap();
    fs::write(
        project.join("scripts/index.ts"),
        format!("import {{ registerComponents }} from {scene_api}; registerComponents({{}});\n"),
    )
    .unwrap();
}

#[test]
fn a_basic_screenshot_uses_the_headless_size_minimum() {
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join("small-basic-screenshot");
    fs::create_dir_all(project.join("scenes")).unwrap();
    fs::write(project.join("scenes/old.scene.json"), "{}").unwrap();
    make_project(&project);

    let path = project.join("screen.png");
    let command = Command::new(env!("CARGO_BIN_EXE_phi"))
        .arg("run")
        .arg(&project)
        .args(["--render-level", "basic", "--frames", "1", "--screenshot"])
        .arg(&path)
        .output()
        .expect("run Phi");
    assert!(
        command.status.success(),
        "Basic screenshot failed: {}",
        String::from_utf8_lossy(&command.stderr)
    );
    let dimensions = image::image_dimensions(&path).expect("read Basic screenshot");
    assert_eq!(dimensions, (16, 32));
}

#[test]
fn a_basic_rpc_capture_uses_the_headless_size_minimum() {
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join("small-basic-rpc-capture");
    fs::create_dir_all(&project).unwrap();
    let mut app = App::new();
    app.insert_resource(RenderSettings {
        level: RenderPreference::Basic,
    });
    let mut rpc = RpcDispatcher::new(32, 7, ProjectFolder::new(project));
    let capture = rpc
        .dispatch(&mut app, "render.capture", json!({}))
        .expect("capture Basic frame");
    let path = capture["saved_path"].as_str().expect("saved path");
    assert_eq!(
        image::image_dimensions(path).expect("read Basic RPC screenshot"),
        (32, 16)
    );
    assert_eq!(capture["width"], 32);
    assert_eq!(capture["height"], 16);
}
