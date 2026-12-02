//! Tests `phi build --web`, which makes the folder of static files of a web game.
//! These tests need Bun, the wasm32 target, the pinned wasm-bindgen CLI and wasm-opt.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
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

/// A copy of a fixture outside the repository, so that it cannot find the repository
/// node_modules.
fn project_outside_repository(fixture_name: &str, name: &str) -> PathBuf {
    let project = std::env::temp_dir().join(format!("phi-build-web-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&project);
    let source = fixture(fixture_name);
    for file in files_in(&source) {
        let target = project.join(&file);
        fs::create_dir_all(target.parent().expect("a folder")).expect("the project folder");
        fs::copy(source.join(&file), &target).expect("a copy of the fixture file");
    }
    project
}

fn build_web(project: &Path, out: &Path) -> Output {
    build_web_with_path(project, out, std::env::var_os("PATH").unwrap_or_default())
}

fn build_web_with_path(project: &Path, out: &Path, path: OsString) -> Output {
    Command::new(env!("CARGO_BIN_EXE_phi"))
        .env("PATH", path)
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

#[test]
fn a_project_without_the_phi_engine_package_gives_an_error_that_says_what_to_install() {
    let project = project_outside_repository("web_two_scenes", "no_package");
    let out = work_folder("no_package").join("web");

    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.contains("phi-engine") && stderr.contains("yarn install"),
        "no clear error: {stderr}"
    );
    assert!(!out.exists(), "the failed build made the output folder");
    fs::remove_dir_all(&project).expect("the project copy goes away");
}

#[test]
fn a_package_of_another_script_protocol_gives_an_error_that_says_what_to_install() {
    let out = work_folder("other_protocol").join("web");

    let output = build_web(&fixture("web_other_protocol"), &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.contains("script protocol 999") && stderr.contains("yarn add phi-engine@"),
        "no clear error: {stderr}"
    );
}

#[test]
fn a_wasm_bindgen_of_another_version_gives_an_error_that_says_what_to_install() {
    let work = work_folder("wasm_bindgen_version");
    let tools = work.join("bin");
    fs::create_dir_all(&tools).expect("the tools folder");
    let fake = tools.join("wasm-bindgen");
    fs::write(&fake, "#!/bin/sh\necho 'wasm-bindgen 0.2.1'\n").expect("the fake wasm-bindgen");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("an executable");
    let mut path = vec![tools];
    path.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let out = work.join("web");

    let output = build_web_with_path(
        &fixture("web_two_scenes"),
        &out,
        std::env::join_paths(path).expect("a PATH"),
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.contains("wasm-bindgen 0.2.1")
            && stderr.contains("cargo install wasm-bindgen-cli --version"),
        "no clear error: {stderr}"
    );
    assert!(!out.exists(), "the failed build made the output folder");
}

/// The file of a program on PATH.
fn on_path(program: &str) -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|folder| folder.join(program))
        .find(|file| file.is_file())
        .unwrap_or_else(|| panic!("{program} is not on PATH"))
}

#[test]
fn a_missing_tool_gives_an_error_that_says_what_to_install() {
    let tools = ["bun", "wasm-bindgen", "wasm-opt"];
    for (missing, install) in [("bun", "https://bun.sh"), ("wasm-opt", "binaryen")] {
        let work = work_folder(&format!("missing_{missing}"));
        let bin = work.join("bin");
        fs::create_dir_all(&bin).expect("the tools folder");
        for tool in tools.iter().filter(|&&tool| tool != missing) {
            std::os::unix::fs::symlink(on_path(tool), bin.join(tool)).expect("a tool link");
        }
        let out = work.join("web");

        let output = build_web_with_path(&fixture("web_two_scenes"), &out, bin.into_os_string());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
        assert!(
            stderr.contains(&format!("needs {missing}")) && stderr.contains(install),
            "no clear error for {missing}: {stderr}"
        );
        assert!(
            !out.exists(),
            "the build without {missing} made the output folder"
        );
    }
}

#[test]
fn a_build_above_the_size_limit_in_phi_toml_fails_after_it_shows_the_sizes() {
    let work = work_folder("size_limit");
    // In the work folder, the project finds the phi-engine package of the repository.
    let project = work.join("game");
    let source = fixture("web_two_scenes");
    for file in files_in(&source) {
        let target = project.join(&file);
        fs::create_dir_all(target.parent().expect("a folder")).expect("the project folder");
        fs::copy(source.join(&file), &target).expect("a copy of the fixture file");
    }
    let mut manifest = fs::read_to_string(project.join("phi.toml")).expect("phi.toml");
    manifest.push_str("\n[web]\nmax_gzip_kb = 1\n");
    fs::write(project.join("phi.toml"), manifest).expect("the limit in phi.toml");

    let output = build_web(&project, &work.join("web"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.contains("above the limit of 1 kB") && stderr.contains("max_gzip_kb"),
        "no clear error: {stderr}"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("phi_web_bg.wasm"), "no sizes: {stdout}");
}

#[test]
fn a_build_does_not_write_to_a_folder_with_other_files() {
    let out = work_folder("other_files");
    fs::write(out.join("notes.txt"), "keep me").expect("a file of the developer");

    let output = build_web(&fixture("web_two_scenes"), &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains("not empty"), "no clear error: {stderr}");
    assert_eq!(files_in(&out), ["notes.txt"]);
}

#[test]
fn a_build_can_use_the_folder_of_a_build_that_failed() {
    let work = work_folder("after_failure");
    let bin = work.join("bin");
    fs::create_dir_all(&bin).expect("the tools folder");
    // This wasm-opt gives its version, and then fails after the build wrote the game files.
    let fake = bin.join("wasm-opt");
    fs::write(
        &fake,
        "#!/bin/sh\n[ \"$1\" = --version ] && echo 'wasm-opt version 0' && exit 0\nexit 1\n",
    )
    .expect("the fake wasm-opt");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("an executable");
    let mut path = vec![bin];
    path.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let out = work.join("web");
    let project = fixture("web_two_scenes");

    let failed = build_web_with_path(&project, &out, std::env::join_paths(path).expect("a PATH"));
    assert_eq!(
        failed.status.code(),
        Some(1),
        "the fake wasm-opt did not fail"
    );
    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
}
