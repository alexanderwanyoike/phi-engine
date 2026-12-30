//! Tests the modules of the `phi-engine` package, its files, and the version that the projects
//! that use it ask for.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn json_file(path: &Path) -> Value {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|err| panic!("{} is not valid JSON: {err}", path.display()))
}

fn package_json(folder: &Path) -> Value {
    json_file(&folder.join("package.json"))
}

/// Gives the Phi projects in a folder of the repository. Each subfolder must be a project, so
/// that a broken project cannot drop out of the tests.
fn project_folders(parent: &str) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = fs::read_dir(repository().join(parent))
        .unwrap_or_else(|err| panic!("cannot read the {parent} folder: {err}"))
        .map(|entry| entry.expect("a folder entry").path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    assert!(!folders.is_empty(), "no projects found in {parent}");
    for folder in &folders {
        assert!(
            folder.join("phi.toml").is_file(),
            "{} has no phi.toml",
            folder.display()
        );
    }
    folders
}

fn example_folders() -> Vec<PathBuf> {
    project_folders("examples")
}

fn template_folders() -> Vec<PathBuf> {
    project_folders("templates")
}

#[test]
fn the_sdk_package_has_the_engine_version() {
    let sdk = package_json(&repository().join("sdk"));
    assert_eq!(sdk["name"], "phi-engine");
    assert_eq!(sdk["version"], env!("CARGO_PKG_VERSION"));
}

/// The names that each module gives at run time. Type names do not exist at run time.
const MODULE_NAMES: [(&str, &[&str]); 13] = [
    ("phi-engine/animation", &["Animator"]),
    ("phi-engine/assets", &["Assets"]),
    ("phi-engine/audio", &["Audio"]),
    ("phi-engine/game", &["Game", "Time"]),
    ("phi-engine/input", &["Cursor", "Input", "Key", "Press"]),
    (
        "phi-engine/math",
        &["Color", "Euler", "Quaternion", "Vector2", "Vector3"],
    ),
    ("phi-engine/particles", &["Particles"]),
    (
        "phi-engine/physics",
        &[
            "Body",
            "Body2D",
            "Body3D",
            "CharacterBody2D",
            "CharacterBody3D",
            "ClothPiece",
            "Collider2D",
            "Collider3D",
            "Joint2D",
            "Joint3D",
            "Physics",
            "Physics2D",
            "PhysicsRig",
        ],
    ),
    (
        "phi-engine/render",
        &[
            "Camera",
            "Environment",
            "PostProcess",
            "TextureCamera2D",
            "TextureCamera3D",
            "ViewLayer",
        ],
    ),
    ("phi-engine/save", &["SaveFile"]),
    (
        "phi-engine/scene",
        &[
            "Component",
            "Mesh3D",
            "PointLight",
            "SpotLight",
            "Scene",
            "Sprite2D",
            "Transform2D",
            "Transform3D",
            "registerComponents",
        ],
    ),
    ("phi-engine/settings", &["Display", "Settings"]),
    (
        "phi-engine/ui",
        &[
            "Bar", "Button", "Choice", "Column", "Icon", "Image", "Layer", "Row", "Slider",
            "Spacer", "Text", "Theme", "Toggle",
        ],
    ),
];

/// Imports a module with Bun from the repository root, as an example does, and gives the
/// names that it exports, or the error of Bun.
fn exported_names(module: &str) -> Result<Vec<String>, String> {
    let script = format!(
        "const module = await import({module:?}); console.log(JSON.stringify(Object.keys(module).sort()));"
    );
    let output = Command::new("bun")
        .args(["--eval", &script])
        .current_dir(repository())
        .output()
        .expect("bun must be installed to import the SDK modules");
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(serde_json::from_slice(&output.stdout).expect("a JSON list of names"))
}

#[test]
fn each_sdk_module_exports_its_names() {
    for (module, names) in MODULE_NAMES {
        let mut expected: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        expected.sort();
        assert_eq!(
            exported_names(module)
                .unwrap_or_else(|error| panic!("cannot import {module}: {error}")),
            expected,
            "{module} exports other names"
        );
    }
}

#[test]
fn the_sdk_package_lists_only_its_modules() {
    let exports = &package_json(&repository().join("sdk"))["exports"];
    let mut entries: Vec<&str> = exports
        .as_object()
        .expect("an exports map")
        .keys()
        .map(String::as_str)
        .collect();
    entries.sort_unstable();
    let modules: Vec<String> = MODULE_NAMES
        .iter()
        .map(|(module, _)| module.replacen("phi-engine", ".", 1))
        .collect();
    assert_eq!(entries, modules);
}

#[test]
fn the_sdk_package_root_exports_nothing() {
    if let Ok(names) = exported_names("phi-engine") {
        panic!("the package root exports {names:?}");
    }
}

/// Lints a source text as the file `file` in `folder`, with the ESLint config of that folder.
/// Gives the lines that `no-restricted-imports` refuses.
fn refused_import_lines(folder: &Path, file: &str, source: &str) -> Vec<u64> {
    let mut eslint = Command::new("node")
        .arg(repository().join("node_modules/eslint/bin/eslint.js"))
        .args(["--stdin", "--stdin-filename", file, "--format", "json"])
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("node and the root node_modules must be installed to run ESLint");
    eslint
        .stdin
        .take()
        .expect("an ESLint input")
        .write_all(source.as_bytes())
        .expect("the source written to ESLint");
    let output = eslint.wait_with_output().expect("an ESLint result");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "ESLint gave no JSON report ({error}): {}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    let messages = report[0]["messages"]
        .as_array()
        .expect("a list of messages");
    assert!(
        messages.iter().all(|message| message["fatal"] != true),
        "ESLint could not read the source: {messages:?}"
    );
    messages
        .iter()
        .filter(|message| message["ruleId"] == "no-restricted-imports")
        .map(|message| message["line"].as_u64().expect("a line number"))
        .collect()
}

/// The first three imports reach the SDK by the package root or by a relative path.
const SDK_IMPORTS: &str = "import { Component } from 'phi-engine';
import { Vector2 } from '../../../sdk/math';
import { registerComponents } from '../../../sdk';
import { Time } from 'phi-engine/game';

export const values = [Component, Vector2, registerComponents, Time];
";

#[test]
fn the_examples_lint_refuses_the_package_root_and_relative_sdk_imports() {
    assert_eq!(
        refused_import_lines(
            &repository(),
            "examples/lampwarden/scripts/index.ts",
            SDK_IMPORTS
        ),
        [1, 2, 3]
    );
}

#[test]
fn the_template_lint_refuses_the_package_root_and_relative_sdk_imports() {
    for folder in template_folders() {
        assert_eq!(
            refused_import_lines(&folder, "scripts/index.ts", SDK_IMPORTS),
            [1, 2, 3],
            "{} lets an import through",
            folder.display()
        );
    }
}

fn packed_files(folder: &Path) -> Vec<String> {
    let output = Command::new("npm")
        .args(["pack", "--dry-run", "--json"])
        .current_dir(folder)
        .output()
        .expect("npm must be installed to run npm pack");
    assert!(
        output.status.success(),
        "npm pack failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).expect("npm pack gives JSON");
    let mut paths: Vec<String> = report[0]["files"]
        .as_array()
        .expect("npm pack lists the files")
        .iter()
        .map(|file| file["path"].as_str().expect("a file path").to_owned())
        .collect();
    paths.sort();
    paths
}

/// Lists the files in all subfolders, so a module in a subfolder that the `files` list
/// leaves out makes the package test fail. npm never packs `node_modules`.
fn package_folder_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).expect("an sdk folder") {
        let path = entry.expect("an sdk entry").path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "node_modules") {
                files.extend(package_folder_files(&path));
            }
        } else {
            files.push(path);
        }
    }
    files
}

fn expected_package_files(sdk: &Path) -> Vec<String> {
    let mut paths: Vec<String> = package_folder_files(sdk)
        .into_iter()
        .filter(|path| path.extension().is_some_and(|extension| extension == "ts"))
        .map(|path| {
            let relative = path.strip_prefix(sdk).expect("a path in the sdk folder");
            relative.to_string_lossy().replace('\\', "/")
        })
        .chain(["README.md".to_owned(), "package.json".to_owned()])
        .collect();
    paths.sort();
    paths
}

#[test]
fn the_sdk_package_has_only_the_sources_the_readme_and_the_manifest() {
    let sdk = repository().join("sdk");
    assert_eq!(packed_files(&sdk), expected_package_files(&sdk));
}

fn copy_folder(from: &Path, to: &Path) {
    for path in package_folder_files(from) {
        let target = to.join(path.strip_prefix(from).expect("a path in the folder"));
        fs::create_dir_all(target.parent().expect("a parent folder")).expect("a copy folder");
        fs::copy(&path, &target).expect("a copied file");
    }
}

#[test]
fn the_sdk_package_leaves_out_files_that_are_not_sources() {
    let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sdk-with-other-files");
    if copy.exists() {
        fs::remove_dir_all(&copy).expect("an old copy removed");
    }
    copy_folder(&repository().join("sdk"), &copy);
    fs::write(copy.join("notes.txt"), "not part of the package").expect("a notes file");
    assert_eq!(packed_files(&copy), expected_package_files(&copy));
}

#[test]
fn each_example_asks_for_the_sdk_of_this_engine_version() {
    let expected = format!("^{}", env!("CARGO_PKG_VERSION"));
    for folder in example_folders() {
        let package = package_json(&folder);
        assert_eq!(
            package["dependencies"]["phi-engine"],
            Value::String(expected.clone()),
            "{} must ask for phi-engine {expected}",
            folder.display()
        );
    }
}

/// The root typecheck script checks the SDK and each example as separate TypeScript programs.
#[test]
fn the_root_typecheck_checks_each_example_as_its_own_project() {
    let root = repository();
    let root_config = json_file(&root.join("tsconfig.json"));
    assert_eq!(
        root_config["include"],
        serde_json::json!(["sdk/**/*.ts"]),
        "the root tsconfig.json must check only the SDK"
    );
    for key in ["files", "references"] {
        assert!(
            root_config.get(key).is_none(),
            "the root tsconfig.json must have no {key}, because each example extends it"
        );
    }
    let typecheck = package_json(&root)["scripts"]["typecheck"]
        .as_str()
        .expect("the root package.json needs a typecheck script")
        .to_owned();
    let commands: Vec<&str> = typecheck.split("&&").map(str::trim).collect();
    assert!(
        commands.contains(&"tsc"),
        "the root typecheck script must run tsc for the SDK"
    );
    for folder in example_folders() {
        let config_path = folder.join("tsconfig.json");
        assert!(
            config_path.is_file(),
            "{} needs its own tsconfig.json",
            folder.display()
        );
        let config = json_file(&config_path);
        assert_eq!(
            config["extends"],
            Value::String("../../tsconfig.json".to_owned()),
            "{} must extend the root tsconfig.json",
            config_path.display()
        );
        assert_eq!(
            config["include"],
            serde_json::json!(["scripts/**/*.ts", "phi-names.d.ts"]),
            "{} must check only the scripts and the names file of its example",
            config_path.display()
        );
        let name = folder
            .file_name()
            .and_then(|name| name.to_str())
            .expect("a folder name");
        let command = format!("tsc -p examples/{name}");
        assert!(
            commands.contains(&command.as_str()),
            "the root typecheck script must run {command}"
        );
    }
}

/// Gives the line numbers of relative paths to the SDK folder, such as `../../sdk` or
/// `./sdk/index`. It reads the text and not the imports, so no import form or quote style
/// can hide a path.
fn relative_sdk_paths(source: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    for (number, line) in source.lines().enumerate() {
        let found = line.match_indices("sdk").any(|(index, _)| {
            let before = &line[..index];
            let after = line[index + 3..].chars().next();
            (before.ends_with("./") || before.ends_with("../"))
                && !after.is_some_and(|next| next.is_alphanumeric() || next == '_' || next == '-')
        });
        if found {
            lines.push(number + 1);
        }
    }
    lines
}

fn script_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).expect("a scripts folder") {
        let path = entry.expect("a scripts entry").path();
        if path.is_dir() {
            files.extend(script_files(&path));
        } else if path.extension().is_some_and(|extension| {
            ["ts", "tsx", "js", "mjs"].contains(&extension.to_string_lossy().as_ref())
        }) {
            files.push(path);
        }
    }
    files
}

#[test]
fn relative_sdk_paths_finds_each_import_form() {
    let source = [
        r#"import a from "../sdk";"#,
        "import '../../sdk/index';",
        "const b = import(`./sdk`);",
        r#"export * from"phi-engine";"#,
        "import { c } from './sdkHelper';",
        r#"import d from "../../../sdk";"#,
    ]
    .join("\n");
    assert_eq!(relative_sdk_paths(&source), [1, 2, 3, 6]);
}

#[test]
fn example_scripts_import_the_sdk_by_its_package_name() {
    for folder in example_folders() {
        for path in script_files(&folder.join("scripts")) {
            let source = fs::read_to_string(&path).expect("a script");
            assert_eq!(
                relative_sdk_paths(&source),
                Vec::<usize>::new(),
                "{} imports the SDK with a relative path on these lines. Use \"phi-engine\".",
                path.display()
            );
        }
    }
}

#[test]
fn each_template_asks_for_the_sdk_of_this_engine_version() {
    let expected = format!("^{}", env!("CARGO_PKG_VERSION"));
    for folder in template_folders() {
        assert_eq!(
            package_json(&folder)["dependencies"]["phi-engine"],
            Value::String(expected.clone()),
            "{} must ask for phi-engine {expected}",
            folder.display()
        );
    }
}

#[test]
fn each_template_has_a_description_and_the_check_scripts() {
    for folder in template_folders() {
        let package = package_json(&folder);
        assert!(
            package["description"]
                .as_str()
                .is_some_and(|text| !text.is_empty()),
            "{} needs a description for phi new --list",
            folder.display()
        );
        for script in ["lint", "typecheck", "format", "format:check"] {
            assert!(
                package["scripts"][script].is_string(),
                "{} needs the {script} script",
                folder.display()
            );
        }
    }
}

#[test]
fn template_scripts_import_the_sdk_by_its_package_name() {
    for folder in template_folders() {
        for path in script_files(&folder.join("scripts")) {
            let source = fs::read_to_string(&path).expect("a script");
            assert_eq!(
                relative_sdk_paths(&source),
                Vec::<usize>::new(),
                "{} imports the SDK with a relative path on these lines. Use \"phi-engine\".",
                path.display()
            );
        }
    }
}
