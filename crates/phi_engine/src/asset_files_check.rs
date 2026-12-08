use std::collections::BTreeSet;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

use phi_asset::AssetPath;

use crate::ProjectError;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn check_paths(
    root: &Path,
    document: &str,
    paths: impl IntoIterator<Item = AssetPath>,
) -> Result<(), ProjectError> {
    for path in paths {
        let file = root.join(path.file().as_path());
        if is_file(&file, std::fs::metadata(&file))? {
            continue;
        }
        return Err(ProjectError::MissingAsset {
            scene: document.to_owned(),
            path: path.to_string(),
        });
    }
    Ok(())
}

pub(crate) fn check_list(
    available: &BTreeSet<String>,
    document: &str,
    paths: impl IntoIterator<Item = AssetPath>,
) -> Result<(), ProjectError> {
    for path in paths {
        if !available.contains(path.file().as_str()) {
            return Err(ProjectError::MissingAsset {
                scene: document.to_owned(),
                path: path.to_string(),
            });
        }
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn is_file(
    path: &Path,
    metadata: std::io::Result<std::fs::Metadata>,
) -> Result<bool, ProjectError> {
    match metadata {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(source) => Err(ProjectError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_web_file_list_reports_the_document_and_label() {
        let paths = [
            AssetPath::new("assets/images/sky.png#face").unwrap(),
            AssetPath::new("assets/images/missing.png#face").unwrap(),
        ];
        let available = std::collections::BTreeSet::from(["assets/images/sky.png".to_owned()]);
        let error = check_list(&available, "scenes/main.scn", paths).unwrap_err();
        assert!(matches!(
            error,
            ProjectError::MissingAsset { scene, path }
                if scene == "scenes/main.scn" && path == "assets/images/missing.png#face"
        ));
    }

    #[test]
    fn metadata_failure_is_not_a_missing_asset() {
        let root = std::env::current_exe().unwrap();
        let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let error = is_file(&root, Err(denied)).unwrap_err();
        assert!(matches!(
            error,
            ProjectError::Io { path, source }
                if path == root && source.kind() == std::io::ErrorKind::PermissionDenied
        ));
    }

    #[test]
    fn a_missing_file_reports_its_document_and_asset_path() {
        let root = std::env::current_exe().unwrap();
        let root = root.parent().unwrap();
        let asset = AssetPath::new("assets/does-not-exist.png#part").unwrap();
        let error = check_paths(root, "prefabs/tree.pfb", [asset]).unwrap_err();
        assert_eq!(
            error.to_string(),
            "document prefabs/tree.pfb needs the missing asset assets/does-not-exist.png#part"
        );
        assert!(matches!(
            error,
            ProjectError::MissingAsset { scene, path }
                if scene == "prefabs/tree.pfb" && path == "assets/does-not-exist.png#part"
        ));
    }
}
