use std::path::Path;

use super::web_build_error::WebBuildError;

/// Fails if Bun cannot find the `phi-engine` package for the project. Bun looks as Node does:
/// in the node_modules folder of the project and of each folder above it.
pub fn require_sdk_package(project: &Path) -> Result<(), WebBuildError> {
    let project = project.canonicalize().map_err(WebBuildError::io(project))?;
    let found = project.ancestors().any(|folder| {
        folder
            .join("node_modules/phi-engine/package.json")
            .is_file()
    });
    if found {
        Ok(())
    } else {
        Err(WebBuildError::MissingSdkPackage(project))
    }
}
