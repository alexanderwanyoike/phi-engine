use std::path::Path;

use phi_rpc::ProjectFolder;

/// The project folder with the scene files of the physics tools.
pub fn folder() -> ProjectFolder {
    ProjectFolder::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../phi_rpc/tests/physics_tools"))
}
