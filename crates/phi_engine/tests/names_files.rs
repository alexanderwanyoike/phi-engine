//! Each example, template and test fixture that the tests run in place commits a
//! phi-names.d.ts that has the names of the project now.

use std::path::{Path, PathBuf};

use phi_engine::{check_names_file, NamesFileState};

/// The fixtures that the tests load in place. A load writes a stale or missing names file, so
/// each one commits a current file, and a test run changes no file of the repository.
const FIXTURES: [&str; 6] = [
    "crates/phi_engine/tests/fixtures/scene_change",
    "crates/phi_cli/tests/fixtures/screenshot_ok",
    "crates/phi_cli/tests/fixtures/screenshot_script_error",
    "crates/phi_cli/tests/fixtures/ui_hud",
    "crates/phi_cli/tests/fixtures/web_two_scenes",
    "crates/phi_cli/tests/fixtures/web_other_protocol",
];

fn in_repository(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn projects_in(folder: &str) -> Vec<PathBuf> {
    let folder = in_repository(folder);
    let mut projects: Vec<PathBuf> = std::fs::read_dir(&folder)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", folder.display()))
        .map(|entry| entry.expect("a project folder").path())
        .filter(|path| path.join(phi_engine::MANIFEST_FILE).is_file())
        .collect();
    projects.sort();
    projects
}

#[test]
fn each_example_template_and_fixture_has_a_current_names_file() {
    let fixtures = FIXTURES.map(in_repository).to_vec();
    let projects = [projects_in("examples"), projects_in("templates"), fixtures].concat();
    assert!(projects.len() >= 10, "found only {projects:?}");
    for project in projects {
        assert_eq!(
            check_names_file(&project).expect("the project files").state,
            NamesFileState::Current,
            "{} needs a new phi-names.d.ts. Run phi types {0} and commit the file.",
            project.display()
        );
    }
}
