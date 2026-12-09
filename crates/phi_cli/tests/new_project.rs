//! Tests `phi new`, which makes a project from a template in the `phi` binary.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository folder")
}

/// Gives an empty work folder for one test, outside the repository.
fn work_folder(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("new_project")
        .join(test);
    match fs::remove_dir_all(&folder) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => panic!("cannot clear {}: {err}", folder.display()),
    }
    fs::create_dir_all(&folder).expect("a work folder");
    folder
}

fn phi_new(work: &Path, args: &[&str]) -> Output {
    phi_new_command(work, args)
        .output()
        .expect("the phi binary runs")
}

fn phi_new_command(work: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_phi"));
    command.arg("new").args(args).current_dir(work);
    command
}

/// Runs `phi new` with only `tools` on PATH.
fn phi_new_with_path(work: &Path, tools: &Path, args: &[&str]) -> Output {
    phi_new_command(work, args)
        .env("PATH", tools)
        .output()
        .expect("the phi binary runs")
}

/// Makes an empty folder for the programs on PATH.
fn tools_folder(work: &Path) -> PathBuf {
    let tools = work.join("tools");
    fs::create_dir_all(&tools).expect("a tools folder");
    tools
}

/// Makes a folder with a program `yarn` that does nothing.
fn folder_with_yarn(work: &Path) -> PathBuf {
    let tools = tools_folder(work);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let yarn = tools.join("yarn");
        fs::write(&yarn, "#!/bin/sh\n").expect("a fake yarn");
        fs::set_permissions(&yarn, fs::Permissions::from_mode(0o755)).expect("an executable");
    }
    #[cfg(windows)]
    fs::write(tools.join("yarn.cmd"), "@echo off\r\n").expect("a fake yarn");
    tools
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("a JSON file")).expect("valid JSON")
}

fn files_in(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("a folder entry").path();
        if path.is_dir() {
            files.extend(files_in(&path));
        } else {
            files.push(path);
        }
    }
    files.sort();
    files
}

#[test]
fn list_shows_each_template_with_its_description() {
    let work = work_folder("list");
    let output = phi_new(&work, &["--list"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let listing = text(&output.stdout);
    let templates = fs::read_dir(repository().join("templates")).expect("the templates folder");
    for entry in templates {
        let folder = entry.expect("a template folder").path();
        let template = folder
            .file_name()
            .and_then(|name| name.to_str())
            .expect("a name");
        let package = read_json(&folder.join("package.json"));
        let description = package["description"].as_str().expect("a description");
        assert!(
            listing.contains(template) && listing.contains(description),
            "{listing}"
        );
    }
    assert_eq!(fs::read_dir(&work).expect("the work folder").count(), 0);
}

#[test]
fn a_new_project_uses_the_2d_template_by_default() {
    let work = work_folder("default");
    let output = phi_new(&work, &["my-game"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let project = work.join("my-game");
    let template = repository().join("templates/2d");
    assert_eq!(
        fs::read_to_string(project.join("scripts/PlayerController.ts")).expect("a script"),
        fs::read_to_string(template.join("scripts/PlayerController.ts")).expect("a script"),
    );
    let stdout = text(&output.stdout);
    assert!(
        stdout.contains("yarn install") && stdout.contains("phi run"),
        "{stdout}"
    );
}

#[test]
fn template_chooses_the_template() {
    let work = work_folder("choose");
    let output = phi_new(&work, &["my-3d-game", "--template", "3d"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let scene = read_json(&work.join("my-3d-game/scenes/main.scn"));
    assert!(scene.get("camera3d").is_some(), "not the 3D scene: {scene}");
}

#[test]
fn a_new_project_has_each_template_file() {
    let work = work_folder("files");
    let output = phi_new(&work, &["my-game", "--template", "2d"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let template = repository().join("templates/2d");
    let project = work.join("my-game");
    let names = |root: &Path| -> Vec<PathBuf> {
        files_in(root)
            .into_iter()
            .map(|path| {
                path.strip_prefix(root)
                    .expect("a file in the folder")
                    .to_path_buf()
            })
            .collect()
    };
    // A local run of the template makes node_modules and .phi, which phi new must not copy.
    let template_files: Vec<PathBuf> = names(&template)
        .into_iter()
        .filter(|path| !path.starts_with("node_modules") && !path.starts_with(".phi"))
        .collect();
    assert_eq!(names(&project), template_files);
    assert!(project.join(".gitignore").is_file());
    assert!(project.join(".gitattributes").is_file());
}

#[test]
fn a_new_project_copies_the_template_lockfile() {
    let work = work_folder("lockfile");
    for template in ["2d", "3d"] {
        let output = phi_new(&work, &[template, "--template", template]);
        assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
        let project_lockfile = work.join(template).join("yarn.lock");
        assert!(
            project_lockfile.is_file(),
            "{template} project has no yarn.lock"
        );
        let template_lockfile = repository()
            .join("templates")
            .join(template)
            .join("yarn.lock");
        assert_eq!(
            fs::read(project_lockfile).expect("the project lockfile"),
            fs::read(template_lockfile).expect("the template lockfile"),
            "{template} project lockfile differs from the template",
        );
    }
}

#[test]
fn phi_new_sets_only_the_project_name_in_phi_toml() {
    let work = work_folder("manifest");
    let output = phi_new(&work, &["My Game", "--template", "2d"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let template =
        fs::read_to_string(repository().join("templates/2d/phi.toml")).expect("phi.toml");
    let expected = template.replacen("name = \"template-2d\"", "name = \"My Game\"", 1);
    assert_ne!(expected, template, "the template name line changed");
    assert_eq!(
        fs::read_to_string(work.join("My Game/phi.toml")).expect("phi.toml"),
        expected
    );
}

#[test]
fn phi_new_sets_the_package_name_in_npm_form() {
    let work = work_folder("package");
    let output = phi_new(&work, &["My Game", "--template", "2d"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let template = read_json(&repository().join("templates/2d/package.json"));
    let package = read_json(&work.join("My Game/package.json"));
    assert_eq!(package["name"], "my-game");
    let mut expected = template.clone();
    expected["name"] = Value::String("my-game".to_string());
    assert_eq!(package, expected);
    let keys = |value: &Value| -> Vec<String> {
        value
            .as_object()
            .expect("an object")
            .keys()
            .cloned()
            .collect()
    };
    assert_eq!(keys(&package), keys(&template), "the key order changed");
}

#[test]
fn phi_new_refuses_a_name_that_npm_does_not_accept() {
    let work = work_folder("invalid_name");
    let output = phi_new(&work, &["game!", "--template", "2d"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stderr).contains('!'),
        "{}",
        text(&output.stderr)
    );
    assert!(!work.join("game!").exists());
}

#[test]
fn phi_new_refuses_a_folder_that_is_not_empty_and_does_not_change_it() {
    let work = work_folder("not_empty");
    let target = work.join("my-game");
    fs::create_dir_all(&target).expect("a folder");
    fs::write(target.join("phi.toml"), "keep").expect("a file");
    let output = phi_new(&work, &["my-game"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stderr).contains("not empty"),
        "{}",
        text(&output.stderr)
    );
    assert_eq!(files_in(&target), [target.join("phi.toml")]);
    assert_eq!(
        fs::read_to_string(target.join("phi.toml")).expect("a file"),
        "keep"
    );
}

#[test]
fn an_unknown_template_gives_the_list_of_templates() {
    let work = work_folder("unknown");
    let output = phi_new(&work, &["my-game", "--template", "4d"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains("4d") && stderr.contains("2d") && stderr.contains("3d"),
        "{stderr}"
    );
    assert!(!work.join("my-game").exists());
}

#[test]
fn a_new_project_has_no_path_from_the_computer_that_built_phi() {
    let work = work_folder("no_path");
    let output = phi_new(&work, &["my-game", "--template", "3d"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let repository = repository().display().to_string();
    // A template can have binary files, for example its start screenshot.
    let needle = repository.as_bytes();
    for file in files_in(&work.join("my-game")) {
        let content = fs::read(&file).expect("a file");
        assert!(
            !content.windows(needle.len()).any(|bytes| bytes == needle),
            "{} contains {repository}",
            file.display()
        );
    }
}

#[test]
fn phi_new_dot_uses_the_name_of_the_current_folder() {
    let work = work_folder("dot").join("dot-game");
    fs::create_dir_all(&work).expect("an empty folder");
    let output = phi_new(&work, &[".", "--template", "2d"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(read_json(&work.join("package.json"))["name"], "dot-game");
}

#[test]
fn list_with_a_folder_is_an_error() {
    let work = work_folder("list_and_folder");
    let output = phi_new(&work, &["my-game", "--list"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(!work.join("my-game").exists());
}

#[test]
fn a_file_as_the_target_gives_a_clear_error() {
    let work = work_folder("file_target");
    fs::write(work.join("my-game"), "keep").expect("a file");
    let output = phi_new(&work, &["my-game"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = text(&output.stderr);
    assert!(stderr.contains("already exists"), "{stderr}");
    assert_eq!(
        fs::read_to_string(work.join("my-game")).expect("the file"),
        "keep"
    );
}

#[test]
fn phi_new_says_how_to_install_yarn_when_yarn_is_not_on_path() {
    let work = work_folder("no_yarn");
    let tools = tools_folder(&work);
    let output = phi_new_with_path(&work, &tools, &["my-game"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "Made my-game from the 2d template.\nYarn is not on PATH.\nNext steps:\n  Install Node.js from https://nodejs.org\n  npm install --global yarn\n  cd my-game\n  yarn install\n  phi run .\n"
    );
}

#[test]
fn phi_new_gives_the_usual_next_steps_when_yarn_is_on_path() {
    let work = work_folder("with_yarn");
    let tools = folder_with_yarn(&work);
    let output = phi_new_with_path(&work, &tools, &["my-game"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "Made my-game from the 2d template.\nNext steps:\n  cd my-game\n  yarn install\n  phi run .\n"
    );
}

#[test]
fn phi_new_writes_a_current_names_file_for_each_template() {
    let work = work_folder("names_file");
    for template in ["2d", "3d"] {
        let folder = format!("game-{template}");
        let output = phi_new(&work, &[&folder, "--template", template]);
        assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));

        let project = work.join(&folder);
        let names = fs::read_to_string(project.join("phi-names.d.ts")).expect("the names file");
        assert!(names.contains("| \"scenes/main.scn\""), "{names}");
        let check = Command::new(env!("CARGO_BIN_EXE_phi"))
            .args(["types", "--check"])
            .arg(&project)
            .output()
            .expect("the phi binary runs");
        assert_eq!(check.status.code(), Some(0), "{}", text(&check.stderr));
    }
}
