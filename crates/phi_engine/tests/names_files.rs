//! Each example and template commits a phi-names.d.ts that has the names of the project now.

use std::path::{Path, PathBuf};

use phi_engine::{check_names_file, NamesFileState};

fn projects_in(folder: &str) -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(folder);
    let mut projects: Vec<PathBuf> = std::fs::read_dir(&folder)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", folder.display()))
        .map(|entry| entry.expect("a project folder").path())
        .filter(|path| path.join(phi_engine::MANIFEST_FILE).is_file())
        .collect();
    projects.sort();
    projects
}

#[test]
fn each_example_and_template_has_a_current_names_file() {
    let projects = [projects_in("examples"), projects_in("templates")].concat();
    assert!(projects.len() >= 5, "found only {projects:?}");
    for project in projects {
        assert_eq!(
            check_names_file(&project).expect("the project files"),
            NamesFileState::Current,
            "{} needs a new phi-names.d.ts. Run phi types {0} and commit the file.",
            project.display()
        );
    }
}
