//! Tests `phi types`, which writes the names of a project to phi-names.d.ts.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const NAMES_FILE: &str = "phi-names.d.ts";
const OUT_OF_DATE: &str = "phi-names.d.ts is out of date. Run phi types and commit the file.";
const MISSING: &str = "phi-names.d.ts is missing. Run phi types and commit the file.";

fn copy_folder(source: &Path, target: &Path) {
    fs::create_dir_all(target).expect("the fixture folder");
    for entry in fs::read_dir(source).expect("the fixture files") {
        let entry = entry.expect("a fixture entry");
        let path = target.join(entry.file_name());
        if entry.file_type().expect("the fixture type").is_dir() {
            copy_folder(&entry.path(), &path);
        } else {
            fs::copy(entry.path(), path).expect("a copy of the fixture file");
        }
    }
}

/// A copy of the phi.toml, scenes and prefabs of a fixture project, with a jump action.
fn project(test: &str) -> PathBuf {
    let project = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("types_command")
        .join(test);
    match fs::remove_dir_all(&project) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            panic!("cannot clear {}: {err}", project.display())
        }
        _ => {}
    }
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/web_two_scenes");
    for folder in ["scenes", "prefabs"] {
        copy_folder(&fixture.join(folder), &project.join(folder));
    }
    fs::create_dir_all(project.join("prefabs/props")).expect("the prefab folder");
    fs::copy(
        fixture.join("prefabs/props/marker.pfb"),
        project.join("prefabs/props/marker.pfb"),
    )
    .expect("a copy of the referenced prefab");
    let manifest = fs::read_to_string(fixture.join("phi.toml")).expect("phi.toml");
    fs::write(
        project.join("phi.toml"),
        format!("{manifest}\n[input.actions]\njump = [{{ device = \"key\", code = \"Space\" }}]\n"),
    )
    .expect("phi.toml");
    project
}

fn phi_types(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_phi"))
        .arg("types")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("the phi binary runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn phi_types_writes_the_names_file_of_the_current_folder() {
    let project = project("write");

    let output = phi_types(&project, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "Wrote phi-names.d.ts.\n");
    let names = fs::read_to_string(project.join(NAMES_FILE)).expect("the names file");
    assert!(names.contains("| \"jump\""), "{names}");
    assert!(names.contains("| \"ui_accept\""), "{names}");

    let output = phi_types(&project, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "phi-names.d.ts is current.\n");
}

#[test]
fn phi_types_takes_the_project_folder() {
    let project = project("folder");
    let parent = project.parent().expect("a parent folder");

    let output = phi_types(parent, &["folder"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert!(project.join(NAMES_FILE).is_file());
}

#[test]
fn the_check_passes_only_for_a_current_file_and_writes_nothing() {
    let project = project("check");
    let file = project.join(NAMES_FILE);

    let output = phi_types(&project, &["--check"]);
    assert_eq!(output.status.code(), Some(1), "a missing file passed");
    assert!(text(&output.stderr).contains(MISSING), "{output:?}");
    assert!(!file.exists(), "the check wrote the file");

    assert_eq!(phi_types(&project, &[]).status.code(), Some(0));
    let output = phi_types(&project, &["--check"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "phi-names.d.ts is current.\n");

    fs::write(&file, "// old names\n").expect("a stale file");
    let output = phi_types(&project, &["--check"]);
    assert_eq!(output.status.code(), Some(1), "a stale file passed");
    assert!(text(&output.stderr).contains(OUT_OF_DATE), "{output:?}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "// old names\n");
}

#[cfg(unix)]
#[test]
fn an_incomplete_write_keeps_the_last_names_file() {
    let project = project("partial_write");
    let names = project.join(NAMES_FILE);
    let previous = "// last good declaration\n";
    fs::write(&names, previous).expect("the previous declaration");
    let manifest = project.join("phi.toml");
    let mut text_with_many_actions = fs::read_to_string(&manifest).expect("phi.toml");
    for index in 0..100 {
        text_with_many_actions.push_str(&format!("extra_long_action_name_{index} = []\n"));
    }
    fs::write(&manifest, text_with_many_actions).expect("many action names");

    let output = Command::new("sh")
        .args(["-c", "trap '' XFSZ; ulimit -f 1; exec \"$@\"", "sh"])
        .args([env!("CARGO_BIN_EXE_phi"), "types"])
        .current_dir(&project)
        .output()
        .expect("phi runs with a file size limit");

    assert_eq!(output.status.code(), Some(1), "{}", text(&output.stderr));
    assert!(text(&output.stderr).contains(NAMES_FILE), "{output:?}");
    assert_eq!(fs::read_to_string(names).expect("the names file"), previous);
}

#[test]
fn a_javascript_project_gets_no_names_file() {
    let project = project("javascript");
    let manifest_path = project.join("phi.toml");
    let manifest = fs::read_to_string(&manifest_path).expect("phi.toml");
    let javascript = manifest.replace("scripts/index.ts", "scripts/index.js");
    assert_ne!(javascript, manifest, "the fixture has no TypeScript entry");
    fs::write(&manifest_path, javascript).expect("phi.toml");

    for args in [&[][..], &["--check"]] {
        let output = phi_types(&project, args);
        assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
        assert!(
            text(&output.stdout).contains("not TypeScript"),
            "{args:?}: {output:?}"
        );
    }
    assert!(!project.join(NAMES_FILE).exists());
}

#[test]
fn a_names_error_with_a_relative_project_path_warns_once() {
    let project = project("relative_names_error");
    fs::create_dir(project.join(NAMES_FILE)).expect("a directory at the names file path");
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .args(["run", ".", "--mcp", "--render-level", "basic"])
        .current_dir(&project)
        .stdin(Stdio::null())
        .output()
        .expect("phi starts the game");
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(
        stderr.matches("Could not write phi-names.d.ts").count(),
        1,
        "{stderr}"
    );
}

#[test]
fn phi_types_fails_without_a_project() {
    let empty = project("empty");
    fs::remove_file(empty.join("phi.toml")).expect("no phi.toml");

    let output = phi_types(&empty, &[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stderr).contains("failed to read the project file"),
        "{output:?}"
    );
}

#[test]
fn a_new_sound_file_changes_the_names_file() {
    let project = project("sound_assets");
    assert_eq!(phi_types(&project, &[]).status.code(), Some(0));
    fs::create_dir_all(project.join("assets/sounds")).expect("the sound folder");
    fs::write(project.join("assets/sounds/step.wav"), []).expect("a sound file");

    let check = phi_types(&project, &["--check"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(phi_types(&project, &[]).status.code(), Some(0));
    let names = fs::read_to_string(project.join(NAMES_FILE)).expect("the names file");
    assert!(
        names.contains("    sounds:\n      | \"assets/sounds/step.wav\";"),
        "{names}"
    );
    assert_eq!(phi_types(&project, &["--check"]).status.code(), Some(0));
}

#[test]
fn phi_types_lists_usable_asset_files_by_kind() {
    let project = project("asset_kinds");
    for name in [
        "assets/models/z.glb",
        "assets/models/a.gltf",
        "assets/models/a.bin",
        "assets/images/hero.PNG",
        "assets/images/hero.jpg",
        "assets/images/hero.jpeg",
        "assets/sounds/music.ogg",
        "assets/sounds/step.wav",
        "assets/sounds/notes.txt",
        "assets/.hidden/secret.png",
        "assets/images/.private.png",
        "assets/sounds/not-a-file.wav/ignored.txt",
    ] {
        let path = project.join(name);
        fs::create_dir_all(path.parent().expect("the asset folder")).unwrap();
        let bytes = match name {
            "assets/models/z.glb" => {
                glb::glb(serde_json::json!({"asset":{"version":"2.0"}}), Vec::new())
            }
            "assets/models/a.gltf" => br#"{"asset":{"version":"2.0"}}"#.to_vec(),
            _ => Vec::new(),
        };
        fs::write(path, bytes).unwrap();
    }
    let output = phi_types(&project, &[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let names = fs::read_to_string(project.join(NAMES_FILE)).expect("the names file");
    assert!(
        names.contains(concat!(
            "    models:\n",
            "      | \"assets/models/a.gltf\"\n",
            "      | \"assets/models/z.glb\";\n",
            "    images:\n",
            "      | \"assets/images/hero.PNG\"\n",
            "      | \"assets/images/hero.jpeg\"\n",
            "      | \"assets/images/hero.jpg\";\n",
            "    sounds:\n",
            "      | \"assets/sounds/music.ogg\"\n",
            "      | \"assets/sounds/step.wav\";\n",
        )),
        "{names}"
    );
}

#[path = "../../phi_scene/tests/gltf_fixture/clip_name_model.rs"]
mod clip_name_model;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;

fn animated_glb() -> Vec<u8> {
    let (root, bytes) = clip_name_model::model_with_clip_names(&[Some("Run"), Some("Idle"), None]);
    glb::glb(root, bytes)
}

#[test]
fn phi_types_warns_when_two_files_give_a_marker_other_times() {
    let project = project("marker_times");
    let model = "assets/models/characters/harrow.glb";
    let markers =
        |time: f32| format!(r#"{{ "markers": {{ "Right_Hook": {{ "contact": {time} }} }} }}"#);
    fs::write(
        project.join("prefabs/harrow.pfb"),
        format!(
            r#"{{ "version": 23, "root": {{ "model": "{model}", "animator": {} }} }}"#,
            markers(0.4)
        ),
    )
    .unwrap();
    fs::write(
        project.join("scenes/arena.scn"),
        format!(
            r#"{{ "version": 23, "entities": [{{ "model": "{model}", "animator": {} }}] }}"#,
            markers(0.41)
        ),
    )
    .unwrap();
    let output = phi_types(&project, &[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        text(&output.stderr),
        format!("warning: {model}: Right_Hook contact is 0.4 in prefabs/harrow.pfb and 0.41 in scenes/arena.scn.\n")
    );
}

#[test]
fn phi_types_lists_the_clip_names_of_each_model() {
    let project = project("clip_names");
    fs::create_dir_all(project.join("assets/models")).unwrap();
    fs::write(project.join("assets/models/animated.glb"), animated_glb()).unwrap();
    fs::write(
        project.join("assets/models/still.gltf"),
        br#"{"asset":{"version":"2.0"}}"#,
    )
    .unwrap();
    let output = phi_types(&project, &[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let names = fs::read_to_string(project.join(NAMES_FILE)).unwrap();
    assert!(names.contains("    clips: {"), "{names}");
    assert!(names.contains("\"assets/models/animated.glb\":"), "{names}");
    assert!(
        names.contains("\"Animation2\"") && names.contains("\"Idle\"") && names.contains("\"Run\""),
        "{names}"
    );
    assert!(
        names.contains("\"assets/models/still.gltf\": never;"),
        "{names}"
    );
}

#[test]
fn phi_types_reads_clip_names_without_opening_the_external_buffers() {
    let project = project("external_clip_names");
    fs::create_dir_all(project.join("assets/models")).unwrap();
    let (mut model, _) =
        clip_name_model::model_with_clip_names(&[Some("Wave"), Some("Wave"), Some("say \"hi\"")]);
    model["buffers"][0]["uri"] = serde_json::json!("not-present.bin");
    fs::write(
        project.join("assets/models/external.gltf"),
        serde_json::to_vec(&model).unwrap(),
    )
    .unwrap();
    let output = phi_types(&project, &[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let names = fs::read_to_string(project.join(NAMES_FILE)).unwrap();
    let line = names
        .lines()
        .find(|line| line.contains(r#""assets/models/external.gltf":"#))
        .unwrap();
    assert_eq!(line.matches(r#""Wave""#).count(), 1, "{line}");
    assert!(line.contains(r#""say \"hi\"""#), "{line}");
}

#[test]
fn a_bad_model_does_not_replace_the_last_names_file() {
    let project = project("bad_clip_names");
    assert_eq!(phi_types(&project, &[]).status.code(), Some(0));
    let previous = fs::read_to_string(project.join(NAMES_FILE)).unwrap();
    fs::create_dir_all(project.join("assets/models")).unwrap();
    fs::write(project.join("assets/models/bad.gltf"), b"not glTF").unwrap();
    let result = phi_types(&project, &[]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert!(
        text(&result.stderr).contains("assets/models/bad.gltf"),
        "{result:?}"
    );
    assert_eq!(
        fs::read_to_string(project.join(NAMES_FILE)).unwrap(),
        previous
    );
}
