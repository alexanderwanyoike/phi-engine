//! Tests `phi build --web`, which makes the folder of static files of a web game.
//! These tests need Bun. A phi without the prebuilt-web-engine feature compiles the engine,
//! so its tests also need the wasm32 target, the pinned wasm-bindgen CLI and wasm-opt.
// The tests make fake tools as shell scripts.
#![cfg(unix)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Removes a folder of an earlier test run, if there is one.
fn remove_old(folder: &Path) {
    match fs::remove_dir_all(folder) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            panic!("cannot remove {}: {err}", folder.display())
        }
        _ => {}
    }
}

/// An empty folder for one test. `name` keeps the tests that run at the same time apart.
fn work_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("build_web_{name}"));
    remove_old(&folder);
    fs::create_dir_all(&folder).expect("the work folder");
    folder
}

/// Copies the files of a fixture project to a new folder.
fn copy_fixture(name: &str, project: &Path) {
    let source = fixture(name);
    for file in files_in(&source) {
        let target = project.join(&file);
        fs::create_dir_all(target.parent().expect("a folder")).expect("the project folder");
        fs::copy(source.join(&file), &target).expect("a copy of the fixture file");
    }
}

/// Gives a copied project its own SDK package, independent of the Cargo target folder.
fn copy_project_with_sdk(name: &str, project: &Path) {
    copy_fixture(name, project);
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../sdk")
        .canonicalize()
        .expect("the repository SDK");
    let modules = project.join("node_modules");
    fs::create_dir_all(&modules).expect("the project node_modules folder");
    symlink(sdk, modules.join("phi-engine")).expect("the local phi-engine package");
}

/// A copy outside the repository with no SDK package.
fn project_outside_repository(fixture_name: &str, name: &str) -> PathBuf {
    let project = std::env::temp_dir().join(format!("phi-build-web-{name}-{}", std::process::id()));
    remove_old(&project);
    copy_fixture(fixture_name, &project);
    project
}

fn build_web(project: &Path, out: &Path) -> Output {
    build_web_with_path(project, out, std::env::var_os("PATH").unwrap_or_default())
}

fn build_web_with_path(project: &Path, out: &Path, path: OsString) -> Output {
    build_web_command(project, out)
        .env("PATH", path)
        .output()
        .expect("the phi binary runs")
}

fn build_web_command(project: &Path, out: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_phi"));
    command
        .args(["build", "--web"])
        .arg(project)
        .arg("--out")
        .arg(out);
    command
}

/// Writes the phi-names.d.ts of a project after a test changes its names.
fn write_names(project: &Path) {
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .arg("types")
        .arg(project)
        .output()
        .expect("the phi binary runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_missing_or_stale_names_file_stops_a_web_build_without_writing_it() {
    let work = work_folder("names_file");
    let project = work.join("game");
    copy_fixture("web_two_scenes", &project);
    let names = project.join("phi-names.d.ts");
    let out = work.join("web");
    fs::remove_file(&names).expect("a project with no names file");

    for (contents, problem) in [(None, "missing"), (Some("old names"), "out of date")] {
        if let Some(text) = contents {
            fs::write(&names, text).expect("a stale names file");
        }
        let output = build_web(&project, &out);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert!(
            stderr.contains(&format!(
                "phi-names.d.ts is {problem}. Run phi types and commit the file."
            )),
            "{stderr}"
        );
        assert!(!out.exists(), "the failed build made the output folder");
        match contents {
            Some(text) => assert_eq!(fs::read_to_string(&names).expect("the old file"), text),
            None => assert!(!names.exists(), "the build wrote the missing file"),
        }
    }
}

#[test]
fn a_javascript_project_builds_without_a_names_file() {
    let work = work_folder("javascript_names");
    let project = work.join("game");
    copy_fixture("web_two_scenes", &project);
    let names = project.join("phi-names.d.ts");
    fs::remove_file(&names).expect("a project with no names file");
    let manifest = project.join("phi.toml");
    let text = fs::read_to_string(&manifest).expect("phi.toml");
    fs::write(
        &manifest,
        text.replace("scripts/index.ts", "scripts/index.js"),
    )
    .expect("a JavaScript entry");
    let script = phi_engine::script::bundle_script(
        &project.join("scripts/index.ts"),
        phi_engine::script::BundleStyle::Minified,
    )
    .expect("a JavaScript bundle");
    fs::write(project.join("scripts/index.js"), script).expect("the JavaScript entry");

    let out = work.join("web");
    let output = build_web(&project, &out);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out.join("game/scripts.js").is_file());
    assert!(!names.exists());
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
            "basic/phi_web.js",
            "basic/phi_web_bg.wasm",
            "engine/fonts/HankenGrotesk-OFL.txt",
            "files.json",
            "full/phi_web.js",
            "full/phi_web_bg.wasm",
            "game/phi.toml",
            "game/prefabs/props/marker.pfb",
            "game/scenes/main.scn",
            "game/scenes/prefabs.scn",
            "game/scenes/second.scn",
            "game/scripts.js",
            "game/shim.js",
            "index.html",
            "licenses/pbr-neutral-Apache-2.0.txt",
            "licenses/tony-mc-mapface-MIT.txt",
            "loader.css",
            "loader.js",
            "phi_web.js",
            "phi_web_bg.wasm",
            "render-level.js",
            "screenshot.webp",
        ]
    );
    assert_ne!(
        fs::read(out.join("phi_web_bg.wasm")).expect("the Standard engine"),
        fs::read(out.join("full/phi_web_bg.wasm")).expect("the Full engine"),
        "Standard and Full must be different"
    );
    let basic = fs::read(out.join("basic/phi_web_bg.wasm")).expect("the Basic engine");
    for other in ["phi_web_bg.wasm", "full/phi_web_bg.wasm"] {
        assert_ne!(
            basic,
            fs::read(out.join(other)).unwrap(),
            "Basic and {other} must be different"
        );
    }
    assert_eq!(
        fs::read(out.join("screenshot.webp")).ok(),
        fs::read(project.join("screenshot.webp")).ok(),
        "screenshot.webp is missing or is not the screenshot of the project"
    );
    assert_eq!(
        fs::read_to_string(out.join("game/phi.toml")).expect("phi.toml"),
        fs::read_to_string(project.join("phi.toml")).expect("the project phi.toml")
    );

    assert_eq!(
        fs::read_to_string(out.join("engine/fonts/HankenGrotesk-OFL.txt")).expect("the license"),
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../phi_ui/fonts/OFL.txt"))
            .expect("the license of the bundled fonts"),
        "engine/fonts/HankenGrotesk-OFL.txt is not the license of the bundled fonts"
    );

    for (packaged, source) in [
        (
            "licenses/pbr-neutral-Apache-2.0.txt",
            "pbr_neutral.LICENSE-APACHE",
        ),
        (
            "licenses/tony-mc-mapface-MIT.txt",
            "tony_mc_mapface.LICENSE-MIT",
        ),
    ] {
        let license = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../phi_render/assets/tonemaps")
            .join(source);
        assert_eq!(
            fs::read(out.join(packaged)).unwrap(),
            fs::read(license).unwrap()
        );
    }

    let prefab = "prefabs/props/marker.pfb";
    assert_eq!(
        fs::read(out.join("game").join(prefab)).unwrap(),
        fs::read(project.join(prefab)).unwrap()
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
    // The page downloads the file list too.
    assert!(
        stdout.contains("files.json"),
        "no gzip size for files.json: {stdout}"
    );
    assert!(stdout.contains("Full total"), "no Full gzip size: {stdout}");
    assert!(
        stdout.contains("Basic total"),
        "no Basic gzip size: {stdout}"
    );
    assert!(
        stdout.contains("Standard total"),
        "no Standard gzip size: {stdout}"
    );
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

/// The file of a program on PATH.
fn on_path(program: &str) -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|folder| folder.join(program))
        .find(|file| file.is_file())
        .unwrap_or_else(|| panic!("{program} is not on PATH"))
}

#[test]
fn a_large_build_succeeds_and_shows_the_sizes() {
    let work = work_folder("large_build");
    let project = work.join("game");
    copy_project_with_sdk("web_two_scenes", &project);
    // Distinct entity names keep the scene large even after gzip.
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut state = 1_u32;
    let entities: Vec<Value> = (0..50_000)
        .map(|_| {
            let name: String = (0..64)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    char::from(alphabet[(state & 63) as usize])
                })
                .collect();
            serde_json::json!({ "name": name })
        })
        .collect();
    let scene = serde_json::json!({ "version": 1, "entities": entities });
    fs::write(project.join("scenes/large.scn"), scene.to_string()).expect("a large scene");
    write_names(&project);

    let output = build_web(&project, &work.join("web"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("game/scenes/large.scn"),
        "no large scene size: {stdout}"
    );
    assert!(
        stdout.contains("phi_web_bg.wasm"),
        "no engine size: {stdout}"
    );
    let total = stdout
        .lines()
        .find(|line| line.ends_with("Standard total"))
        .and_then(|line| line.split_whitespace().next())
        .and_then(|size| size.parse::<f64>().ok())
        .expect("the total gzip size in kB");
    assert!(total > 2000.0, "the build is not large enough: {total} kB");
}

#[test]
fn a_manifest_with_the_removed_size_limit_says_to_remove_it() {
    let work = work_folder("legacy_size_limit");
    let project = work.join("game");
    copy_project_with_sdk("web_two_scenes", &project);
    let mut manifest = fs::read_to_string(project.join("phi.toml")).expect("phi.toml");
    manifest.push_str("\n[web]\nmax_gzip_kb = 100000\n");
    fs::write(project.join("phi.toml"), manifest).expect("the old limit in phi.toml");
    let out = work.join("web");

    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.contains("max_gzip_kb") && stderr.contains("remove") && stderr.contains("phi.toml"),
        "no clear error: {stderr}"
    );
    assert!(!out.exists(), "the failed build made the output folder");
}

#[test]
fn a_project_of_each_template_builds_for_the_web() {
    let templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates");
    for template in ["2d", "3d"] {
        let project = templates.join(template);
        let manifest: toml::Table = fs::read_to_string(project.join("phi.toml"))
            .expect("phi.toml")
            .parse()
            .expect("a TOML file");
        assert!(
            manifest.get("web").is_none(),
            "the {template} template has its own [web] settings"
        );

        let output = build_web(
            &project,
            &work_folder(&format!("template_{template}")).join("web"),
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "the {template} template: {stderr}");
    }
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
fn a_build_does_not_remove_a_folder_with_a_files_json_of_another_program() {
    let out = work_folder("other_files_json");
    fs::write(out.join("files.json"), r#"{"files":[]}"#).expect("a file list of another program");
    fs::write(out.join("notes.txt"), "keep me").expect("a file of the developer");

    let output = build_web(&fixture("web_two_scenes"), &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains("not empty"), "no clear error: {stderr}");
    assert_eq!(files_in(&out), ["files.json", "notes.txt"]);
}

#[test]
fn the_web_build_copies_the_font_files_that_phi_toml_lists() {
    let work = work_folder("fonts");
    let project = work.join("game");
    copy_project_with_sdk("web_two_scenes", &project);
    let font = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../phi_ui/tests/fonts/CapFromH-Regular.ttf"),
    )
    .expect("a font file");
    fs::create_dir_all(project.join("fonts")).expect("the fonts folder");
    fs::write(project.join("fonts/Title.ttf"), &font).expect("the font of the project");
    let mut manifest = fs::read_to_string(project.join("phi.toml")).expect("phi.toml");
    manifest.push_str("\n[ui]\nfonts = [\"fonts/Title.ttf\"]\n");
    fs::write(project.join("phi.toml"), manifest).expect("the font in phi.toml");
    write_names(&project);
    let out = work.join("web");

    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(
        fs::read(out.join("game/fonts/Title.ttf")).ok() == Some(font),
        "game/fonts/Title.ttf is missing or is not the font of the project"
    );
    let list: Value =
        serde_json::from_str(&fs::read_to_string(out.join("files.json")).expect("the file list"))
            .expect("the file list is JSON");
    let title = list["files"]
        .as_array()
        .expect("the files")
        .iter()
        .find(|file| file["path"] == "game/fonts/Title.ttf")
        .expect("the file list names the font");
    assert_eq!(title["kind"], "font");
}

#[test]
fn a_missing_font_in_phi_toml_stops_the_web_build_with_its_path() {
    let out = work_folder("missing_font").join("web");

    let output = build_web(&fixture("missing_font"), &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.contains("fonts/Missing.ttf"),
        "no font path: {stderr}"
    );
    assert!(!out.exists(), "the failed build made the output folder");
}

#[test]
fn a_scene_file_with_the_old_extension_stops_the_web_build_with_the_new_name() {
    let work = work_folder("old_scene_extension");
    let project = work.join("game");
    copy_project_with_sdk("web_two_scenes", &project);
    fs::rename(
        project.join("scenes/second.scn"),
        project.join("scenes/second.scene.json"),
    )
    .expect("the old name of the second scene");
    let out = work.join("web");

    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.contains("scenes/second.scene.json")
            && stderr.contains("Rename it to scenes/second.scn"),
        "no rename error: {stderr}"
    );
    assert!(!out.exists(), "the failed build made the output folder");
}

#[test]
fn a_project_without_a_screenshot_stops_the_web_build_and_says_how_to_make_one() {
    let work = work_folder("no_screenshot");
    let project = work.join("game");
    copy_project_with_sdk("web_two_scenes", &project);
    fs::remove_file(project.join("screenshot.webp")).expect("no screenshot in the project");
    let out = work.join("web");

    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.contains("screenshot.webp") && stderr.contains("phi run"),
        "no clear error: {stderr}"
    );
    assert!(!out.exists(), "the failed build made the output folder");
}

#[test]
fn the_loader_page_shows_the_name_and_the_controls_of_the_project_as_html_text() {
    let work = work_folder("loader_page");
    let project = work.join("game");
    copy_project_with_sdk("web_two_scenes", &project);
    let manifest = fs::read_to_string(project.join("phi.toml"))
        .expect("phi.toml")
        .replace("name = \"web_two_scenes\"", "name = \"Lamps & <Glooms>\"");
    let input = r#"
[input.actions]
light = [{ device = "key", code = "Space" }, { device = "gamepad", code = "South" }]

[input.axes.move_x]
positive = [{ device = "key", code = "D" }, { device = "key", code = "Right" }]
negative = [{ device = "key", code = "A" }, { device = "key", code = "Left" }]
gamepad_axis = "LeftStickX"
"#;
    fs::write(project.join("phi.toml"), manifest + input).expect("the project phi.toml");
    write_names(&project);
    let out = work.join("web");

    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");

    let page = fs::read_to_string(out.join("index.html")).expect("index.html");
    for expected in [
        "<title>Lamps &amp; &lt;Glooms&gt;</title>",
        "<h1>Lamps &amp; &lt;Glooms&gt;</h1>",
        "<th scope=\"row\">Light</th><td>Space</td><td>South button</td>",
        "<th scope=\"row\">Move x</th><td>A, Left arrow, D, Right arrow</td><td>Left stick, left and right</td>",
    ] {
        assert!(
            page.contains(expected),
            "no {expected} in index.html:\n{page}"
        );
    }
    assert!(
        !page.contains("{{"),
        "a placeholder is left in index.html:\n{page}"
    );
}

/// Tests of a phi that compiles the engine from the repository, as a contributor builds it.
#[cfg(not(feature = "prebuilt-web-engine"))]
mod engine_from_source {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// Writes a shell script as a program in the folder.
    fn fake_tool(folder: &Path, name: &str, script: &str) {
        fs::create_dir_all(folder).expect("the tools folder");
        let file = folder.join(name);
        fs::write(&file, format!("#!/bin/sh\n{script}\n")).expect("the fake tool");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).expect("an executable");
    }

    /// PATH with the folder first, so that its programs come before the real ones.
    fn path_with_first(folder: PathBuf) -> OsString {
        let mut folders = vec![folder];
        folders.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        std::env::join_paths(folders).expect("a PATH")
    }

    #[test]
    fn opposite_web_backends_do_not_share_a_raw_engine_path() {
        let work = work_folder("backend_paths");
        let tools = work.join("bin");
        let cache = work.join("target");
        let log = work.join("cargo-paths");
        fake_tool(
            &tools,
            "cargo",
            r#"
if [ "$1" = metadata ]; then
    printf '{"target_directory":"%s"}\n' "$PHI_TEST_CACHE"
    exit 0
fi
target="$PHI_TEST_CACHE"
while [ "$#" -gt 0 ]; do
    case "$1" in
        --target-dir) target="$2"; shift ;;
        --features) backend="$2"; shift ;;
    esac
    shift
done
path="$target/wasm32-unknown-unknown/web-release/phi_web.wasm"
printf '%s\t%s\n' "$backend" "$path" >> "$PHI_TEST_PATHS"
printf '{"reason":"compiler-artifact","target":{"name":"phi_web"},"filenames":["%s"]}\n' "$path"
"#,
        );
        let version = Command::new("wasm-bindgen")
            .arg("--version")
            .output()
            .expect("the pinned wasm-bindgen runs");
        assert!(version.status.success());
        let version = String::from_utf8(version.stdout).expect("the version is UTF-8");
        fake_tool(
            &tools,
            "wasm-bindgen",
            &format!(
                "[ \"$1\" = --version ] && printf '%s\\n' '{}'\nexit 0",
                version.trim()
            ),
        );
        fake_tool(&tools, "wasm-opt", "exit 0");

        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .arg("build-web-engine")
            .arg(work.join("engine"))
            .env("PATH", path_with_first(tools))
            .env("PHI_TEST_CACHE", &cache)
            .env("PHI_TEST_PATHS", &log)
            .output()
            .expect("the phi binary runs");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let paths = fs::read_to_string(log).expect("cargo invocation paths");
        let paths: BTreeMap<_, _> = paths
            .lines()
            .map(|line| line.split_once('\t').expect("the backend and its artifact"))
            .collect();
        assert_ne!(
            paths["webgl"], paths["webgpu"],
            "one Cargo build can replace the other backend's raw engine"
        );
    }

    #[test]
    fn the_engine_is_compiled_with_the_web_profile() {
        let output = build_web(
            &fixture("web_two_scenes"),
            &work_folder("web_profile").join("web"),
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
        // Cargo names the profile of each build on stderr.
        assert!(
            stderr.contains("`web-release` profile"),
            "the engine was not built with the web profile: {stderr}"
        );
    }

    /// scripts/build-web-engine.sh runs this command for the engine files of a release phi.
    #[test]
    fn the_engine_command_writes_only_the_engine_files_of_the_web_build() {
        let work = work_folder("engine_command");
        let engine = work.join("engine");
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .arg("build-web-engine")
            .arg(&engine)
            .output()
            .expect("the phi binary runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
        let expected = [
            "basic/phi_web.js",
            "basic/phi_web_bg.wasm",
            "full/phi_web.js",
            "full/phi_web_bg.wasm",
            "licenses/pbr-neutral-Apache-2.0.txt",
            "licenses/tony-mc-mapface-MIT.txt",
            "phi_web.js",
            "phi_web_bg.wasm",
        ];
        assert_eq!(files_in(&engine), expected);

        let web = work.join("web");
        let output = build_web(&fixture("web_two_scenes"), &web);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
        for file in expected {
            assert!(
                fs::read(engine.join(file)).expect("an engine file")
                    == fs::read(web.join(file)).expect("an engine file of the web build"),
                "{file} of the engine command is not {file} of phi build --web"
            );
        }
    }

    #[test]
    fn a_wasm_bindgen_of_another_version_gives_an_error_that_says_what_to_install() {
        let work = work_folder("wasm_bindgen_version");
        let tools = work.join("bin");
        fake_tool(&tools, "wasm-bindgen", "echo 'wasm-bindgen 0.2.1'");
        let out = work.join("web");

        let output = build_web_with_path(&fixture("web_two_scenes"), &out, path_with_first(tools));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
        assert!(
            stderr.contains("wasm-bindgen 0.2.1")
                && stderr.contains("cargo install wasm-bindgen-cli --version"),
            "no clear error: {stderr}"
        );
        assert!(!out.exists(), "the failed build made the output folder");
    }

    #[test]
    fn a_missing_wasm_opt_gives_an_error_that_says_what_to_install() {
        let work = work_folder("missing_wasm_opt");
        let bin = work.join("bin");
        fs::create_dir_all(&bin).expect("the tools folder");
        for tool in ["bun", "wasm-bindgen"] {
            std::os::unix::fs::symlink(on_path(tool), bin.join(tool)).expect("a tool link");
        }
        let out = work.join("web");

        let output = build_web_with_path(&fixture("web_two_scenes"), &out, bin.into_os_string());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
        assert!(
            stderr.contains("needs wasm-opt") && stderr.contains("binaryen"),
            "no clear error: {stderr}"
        );
        assert!(
            !out.exists(),
            "the build without wasm-opt made the output folder"
        );
    }

    #[test]
    fn a_build_can_use_the_folder_of_a_build_that_failed() {
        let work = work_folder("after_failure");
        let bin = work.join("bin");
        // This wasm-opt gives its version, and then fails after the build wrote the game files.
        fake_tool(
            &bin,
            "wasm-opt",
            "[ \"$1\" = --version ] && echo 'wasm-opt version 0' && exit 0\nexit 1",
        );
        let out = work.join("web");
        let project = fixture("web_two_scenes");

        let failed = build_web_with_path(&project, &out, path_with_first(bin));
        assert_eq!(
            failed.status.code(),
            Some(1),
            "the fake wasm-opt did not fail"
        );
        let output = build_web(&project, &out);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    }

    #[test]
    fn the_cargo_settings_of_the_current_folder_do_not_change_the_engine_build() {
        let work = work_folder("cargo_settings");
        fs::create_dir_all(work.join(".cargo")).expect("the cargo settings folder");
        fs::write(work.join(".cargo/config.toml"), "this is not TOML").expect("bad cargo settings");

        let output = build_web_command(&fixture("web_two_scenes"), &work.join("web"))
            .current_dir(&work)
            .output()
            .expect("the phi binary runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    }
}

/// Tests of a phi with the engine files in it, as a release builds it. Copy the files of
/// tests/fixtures/web_engine to web-engine/ before you build phi with the feature.
#[cfg(feature = "prebuilt-web-engine")]
mod engine_files_in_phi {
    use super::*;

    #[test]
    fn the_web_build_writes_the_engine_files_of_phi_and_needs_only_bun() {
        let work = work_folder("engine_files_in_phi");
        let bin = work.join("bin");
        fs::create_dir_all(&bin).expect("the tools folder");
        std::os::unix::fs::symlink(on_path("bun"), bin.join("bun")).expect("a link to bun");
        let out = work.join("web");

        let output = build_web_with_path(&fixture("web_two_scenes"), &out, bin.into_os_string());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
        let engine_files = Path::new(env!("CARGO_MANIFEST_DIR")).join("web-engine");
        for file in [
            "phi_web_bg.wasm",
            "phi_web.js",
            "full/phi_web_bg.wasm",
            "full/phi_web.js",
            "basic/phi_web_bg.wasm",
            "basic/phi_web.js",
        ] {
            let in_phi = fs::read(engine_files.join(file)).expect("an engine file of phi");
            assert!(
                fs::read(out.join(file)).ok() == Some(in_phi),
                "{file} is missing or is not the engine file of phi"
            );
        }
    }
}

#[test]
fn the_web_build_ships_each_non_hidden_asset_and_lists_its_size() {
    let folder = work_folder("assets");
    let project = folder.join("project");
    let out = folder.join("web");
    copy_fixture("web_two_scenes", &project);
    let files = [
        ("assets/sounds/step.wav", &[1, 2, 3][..]),
        ("assets/models/crate.bin", &[0, 255, 7, 8][..]),
        ("assets/.private", &[9][..]),
        ("assets/.cache/image.png", &[9][..]),
    ];
    for (path, data) in files {
        let file = project.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, data).unwrap();
    }
    write_names(&project);

    write_names(&project);
    let output = build_web(&project, &out);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(out.join("files.json")).unwrap()).unwrap();
    let listed = manifest["files"].as_array().unwrap();
    for (path, data) in &files[..2] {
        let packaged = format!("game/{path}");
        assert_eq!(fs::read(out.join(&packaged)).unwrap(), *data);
        assert!(listed
            .iter()
            .any(|entry| entry["path"] == packaged && entry["size"] == data.len()));
    }
    for (path, _) in &files[2..] {
        assert!(!out.join("game").join(path).exists());
        assert!(!listed
            .iter()
            .any(|entry| entry["path"] == format!("game/{path}")));
    }
    assert!(String::from_utf8_lossy(&output.stdout).contains("Assets total"));
}

#[path = "build_web/asset_classification.rs"]
mod asset_classification;

#[path = "build_web/shaders.rs"]
mod shaders;
