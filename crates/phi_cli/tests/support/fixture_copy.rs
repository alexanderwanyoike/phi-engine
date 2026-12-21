use std::path::{Path, PathBuf};

use super::fixture_files::{copy_fixture, remove_old};

/// The folder of the copy of a fixture for the test `name`. `phi run` writes the names file of
/// its project, so a run in place would change a tracked file. Bun finds the `phi-engine` package
/// of a script in the workspace of the repository, so the copy stays in the repository, in a
/// folder that git ignores.
pub fn copy_folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixture-copies")
        .join(name)
}

/// A new copy of `fixture` for the test `name`.
pub fn fresh_copy(fixture: &str, name: &str) -> PathBuf {
    let project = copy_folder(name);
    remove_old(&project);
    copy_fixture(fixture, &project);
    project
}
