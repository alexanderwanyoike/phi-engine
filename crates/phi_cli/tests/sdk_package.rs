//! Tests that the `phi-engine` package and the projects that use it agree on one version.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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

fn example_folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = fs::read_dir(repository().join("examples"))
        .expect("the examples folder")
        .map(|entry| entry.expect("an examples entry").path())
        .filter(|path| path.join("phi.toml").is_file())
        .collect();
    folders.sort();
    assert!(!folders.is_empty(), "no example projects found");
    folders
}

#[test]
fn the_sdk_package_has_the_engine_version() {
    let sdk = package_json(&repository().join("sdk"));
    assert_eq!(sdk["name"], "phi-engine");
    assert_eq!(sdk["version"], env!("CARGO_PKG_VERSION"));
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

/// Lists the `.ts` files in all subfolders, so a module in a subfolder that the `files`
/// list leaves out makes the package test fail.
fn source_files(root: &Path, folder: &Path, paths: &mut Vec<String>) {
    for entry in fs::read_dir(folder).expect("an sdk folder") {
        let path = entry.expect("an sdk entry").path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "node_modules") {
                source_files(root, &path, paths);
            }
        } else if path.extension().is_some_and(|extension| extension == "ts") {
            let relative = path.strip_prefix(root).expect("a path in the sdk folder");
            paths.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

fn expected_package_files(sdk: &Path) -> Vec<String> {
    let mut paths = vec!["README.md".to_owned(), "package.json".to_owned()];
    source_files(sdk, sdk, &mut paths);
    paths.sort();
    paths
}

#[test]
fn the_sdk_package_has_only_the_sources_the_readme_and_the_manifest() {
    let sdk = repository().join("sdk");
    assert_eq!(packed_files(&sdk), expected_package_files(&sdk));
}

fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("a copy folder");
    for entry in fs::read_dir(from).expect("a folder to copy") {
        let path = entry.expect("an entry to copy").path();
        let target = to.join(path.file_name().expect("a file name"));
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "node_modules") {
                copy_folder(&path, &target);
            }
        } else {
            fs::copy(&path, &target).expect("a copied file");
        }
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
