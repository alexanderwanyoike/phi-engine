//! Tests `phi build --web`, which makes the folder of static files of a web game.
//! These tests need Bun, the wasm32 target, the pinned wasm-bindgen CLI and wasm-opt.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// An empty folder for one test. `name` keeps the tests that run at the same time apart.
fn work_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("build_web_{name}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the work folder");
    folder
}

fn build_web(project: &Path, out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_phi"))
        .args(["build", "--web"])
        .arg(project)
        .arg("--out")
        .arg(out)
        .output()
        .expect("the phi binary runs")
}

/// The paths of all the files in a folder, relative to it, with `/` between the parts.
fn files_in(folder: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(current) = folders.pop() {
        for entry in fs::read_dir(&current).expect("a readable folder") {
            let path = entry.expect("a folder entry").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let relative = path.strip_prefix(folder).expect("a path in the folder");
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    files.sort();
    files
}

#[test]
fn the_web_build_makes_the_game_folder_with_the_file_sizes() {
    let out = work_folder("folder").join("web");
    let project = fixture("web_two_scenes");

    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");

    assert_eq!(
        files_in(&out),
        [
            "files.json",
            "game/phi.toml",
            "game/scenes/main.scene.json",
            "game/scenes/second.scene.json",
            "game/scripts.js",
            "game/shim.js",
            "index.html",
            "phi_web.js",
            "phi_web_bg.wasm",
        ]
    );
    assert_eq!(
        fs::read_to_string(out.join("game/phi.toml")).expect("phi.toml"),
        fs::read_to_string(project.join("phi.toml")).expect("the project phi.toml")
    );

    let files_json: Value =
        serde_json::from_str(&fs::read_to_string(out.join("files.json")).expect("files.json"))
            .expect("files.json is JSON");
    let sizes: BTreeMap<String, u64> = files_json["files"]
        .as_array()
        .expect("a list of files")
        .iter()
        .map(|file| {
            (
                file["path"].as_str().expect("a path").to_owned(),
                file["size"].as_u64().expect("a size"),
            )
        })
        .collect();
    let expected: BTreeMap<String, u64> = files_in(&out)
        .into_iter()
        .filter(|path| path != "files.json")
        .map(|path| {
            let size = fs::metadata(out.join(&path)).expect("the file").len();
            (path, size)
        })
        .collect();
    assert_eq!(sizes, expected);

    let stdout = String::from_utf8_lossy(&output.stdout);
    for path in expected.keys() {
        assert!(
            stdout.contains(path.as_str()),
            "no gzip size for {path}: {stdout}"
        );
    }
    assert!(stdout.contains("Total"), "no total gzip size: {stdout}");
}
