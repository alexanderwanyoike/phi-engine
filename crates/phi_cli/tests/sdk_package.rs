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

/// Gives the module names after `from "` in a TypeScript file.
fn imported_modules(source: &str) -> Vec<&str> {
    source
        .split("from \"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[test]
fn example_scripts_import_the_sdk_by_its_package_name() {
    for folder in example_folders() {
        for entry in fs::read_dir(folder.join("scripts")).expect("a scripts folder") {
            let path = entry.expect("a scripts entry").path();
            if path.extension().is_none_or(|extension| extension != "ts") {
                continue;
            }
            let source = fs::read_to_string(&path).expect("a script");
            for module in imported_modules(&source) {
                assert!(
                    !(module.starts_with('.') && module.split('/').any(|part| part == "sdk")),
                    "{} imports the SDK as {module:?}. Use \"phi-engine\".",
                    path.display()
                );
            }
        }
    }
}
