//! Tests that the `phi-engine` package and the projects that use it agree on one version.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn package_json(folder: &Path) -> Value {
    let path = folder.join("package.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|err| panic!("{} is not valid JSON: {err}", path.display()))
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
