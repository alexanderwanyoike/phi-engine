#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/skinned_mesh.rs"]
mod skin;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{json, Value};

const FILE: &str = "assets/models/strip.glb";

fn folder(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("asset_inspect")
        .join(name);
    fs::create_dir_all(path.join("assets/models")).unwrap();
    path
}

fn model() -> (Value, Vec<u8>) {
    let (mut root, mut bin) = skin::skinned_mesh();
    root["asset"]["generator"] = json!("Phi inspect fixture");
    root["meshes"][0]["name"] = json!("Strip");
    root["skins"][0]["name"] = json!("Armature");
    let clip = animation::add_animation(&mut root, Some("Move"));
    animation::add_track(
        &mut root,
        &mut bin,
        clip,
        animation::Track {
            node: 1,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 0.5, 1.0],
            values: &[[0.0, 1.0, 0.0], [0.5, 1.0, 0.0], [1.0, 1.0, 0.0]],
        },
    );
    (root, bin)
}

fn inspect(dir: &Path, file: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_phi"))
        .args(["asset", "inspect", file])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

#[test]
fn asset_inspect_json_reports_the_skin_joints_mesh_and_clip() {
    let project = folder("report_json");
    let (root, bin) = model();
    fs::write(project.join(FILE), glb::glb(root, bin)).unwrap();
    let result = inspect(&project, FILE, &["--json"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["path"], FILE);
    assert_eq!(report["version"], "2.0");
    assert_eq!(report["generator"], "Phi inspect fixture");
    let skin = &report["skins"][0];
    assert_eq!(skin["label"], "Skin0");
    assert_eq!(skin["joint_count"], 2);
    assert_eq!(skin["root"]["name"], "Armature");
    assert_eq!(skin["joints"][0]["name"], "Root");
    assert_eq!(skin["joints"][1]["name"], "Tip");
    let mesh = &report["meshes"][0];
    assert_eq!(mesh["label"], "Mesh0/Primitive0");
    assert_eq!(mesh["vertex_count"], 12);
    assert_eq!(mesh["skins"], json!(["Skin0"]));
    assert_eq!(mesh["weights_per_vertex"], 4);
    let clip = &report["clips"][0];
    assert_eq!(clip["name"], "Move");
    assert_eq!(clip["length"].as_f64(), Some(1.0));
    assert_eq!(clip["keys"], 3);
    assert_eq!(clip["fps"].as_f64(), Some(2.0));
    assert_eq!(clip["interpolation"], json!(["LINEAR"]));
    assert_eq!(clip["root_motion"][0]["joint"], "Root");
    assert_eq!(clip["root_motion"][0]["distance"].as_f64(), Some(0.0));
    assert_eq!(report["warnings"], json!([]));
}

#[path = "../../phi_scene/tests/gltf_fixture/inspection.rs"]
mod warning_fixture;

#[test]
fn asset_inspect_text_shows_the_report_and_preparation_warnings() {
    let project = folder("report_text");
    let (root, bin) = warning_fixture::model_with_inspect_warnings();
    fs::write(project.join(FILE), glb::glb(root, bin)).unwrap();
    let result = inspect(&project, FILE, &[]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = String::from_utf8_lossy(&result.stdout);
    for expected in [
        "glTF 2.0",
        "Scene0:",
        "Skin0:",
        "2 joints (limit 256)",
        "root Armature, scale 0.01",
        "  Root\n    Root",
        "Mesh0/Primitive0",
        "12 vertices",
        "4 weights for each vertex",
        "Clips:",
        "Animation0",
        "STEP",
        "Warnings:",
        "moves 2.80 m",
        "Vertex count: 1",
    ] {
        assert!(text.contains(expected), "{expected} missing in {text}");
    }
}

#[test]
fn asset_inspect_reads_a_standalone_gltf_and_its_buffer() {
    let project = folder("external_gltf");
    let (mut root, bin) = model();
    root["buffers"][0]["uri"] = json!("geometry.bin");
    root["images"] = json!([{"uri":"unavailable.png"}]);
    fs::write(
        project.join("local.gltf"),
        serde_json::to_vec(&root).unwrap(),
    )
    .unwrap();
    fs::write(project.join("geometry.bin"), bin).unwrap();
    let result = inspect(&project, "local.gltf", &["--json"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["path"], "local.gltf");
    assert_eq!(report["skins"][0]["joint_count"], 2);
    assert_eq!(report["clips"][0]["name"], "Move");
}

#[test]
fn the_text_summary_uses_singular_names_for_one_item() {
    let project = folder("singular");
    let (root, bin) = model();
    fs::write(project.join(FILE), glb::glb(root, bin)).unwrap();
    let result = inspect(&project, FILE, &[]);
    assert!(result.status.success());
    let text = String::from_utf8_lossy(&result.stdout);
    assert!(text.contains("Scene0: 1 mesh, 1 skin, 1 clip"), "{text}");
}

#[test]
fn asset_inspect_accepts_the_model_extension_in_uppercase() {
    let project = folder("uppercase");
    let file = "assets/models/strip.GLB";
    let (root, bin) = model();
    fs::write(project.join(file), glb::glb(root, bin)).unwrap();
    let result = inspect(&project, file, &["--json"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["path"], file);
    assert_eq!(report["clips"][0]["name"], "Move");
}
