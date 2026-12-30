//! Each example, template and test fixture commits a phi-names.d.ts that has the names of the
//! project now.

use std::path::{Path, PathBuf};

use phi_engine::{check_names_file, NamesFileState, NAMES_FILE};

/// The fixtures that `yarn test:web:build` builds. A web build refuses a stale or missing names
/// file, so each one commits a current file. The animation, layers, markers and fonts fixtures are
/// not here, because their names need a model or font files that a build script copies. Their
/// build scripts, `layer_fixture.rs` and `marker_fixture.rs` check their files.
const WEB_FIXTURES: [&str; 7] = [
    "tests/replay/jump-buffer",
    "tests/web/mouse-look-project",
    "tests/web/fixtures/material-maps",
    "tests/web/fixtures/portal",
    "tests/web/fixtures/shaders",
    "tests/web/fixtures/sky-2d",
    "tests/web/fixtures/sky-light-file",
];

/// The guide projects whose model a test makes in code, so a clean checkout has no model to read the
/// names from. `guide_cloth.rs` and `guide_ragdolls.rs` make the model and check the file.
const MADE_MODEL_GUIDES: [&str; 2] = ["tests/guides/cloth", "tests/guides/ragdolls"];

/// The folders of the projects that Rust tests load in place. A load in place writes a stale
/// names file, so a test run would hide it. Each project that commits a names file is checked,
/// also a new one. A web fixture in these folders is checked two times.
const RUST_FIXTURE_FOLDERS: [&str; 4] = [
    "crates/phi_cli/tests/fixtures",
    "crates/phi_engine/tests/fixtures",
    "tests/guides",
    "tests/replay",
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
    let mut projects = [projects_in("examples"), projects_in("templates")].concat();
    projects.extend(WEB_FIXTURES.map(in_repository));
    let made_model_guides = MADE_MODEL_GUIDES.map(in_repository);
    projects.extend(
        RUST_FIXTURE_FOLDERS
            .iter()
            .flat_map(|folder| projects_in(folder))
            .filter(|project| project.join(NAMES_FILE).is_file())
            .filter(|project| !made_model_guides.contains(project)),
    );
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
