#[cfg(test)]
mod tests {
    use super::*;
    use phi_asset::AssetPath;

    #[test]
    fn metadata_failure_is_not_a_missing_asset() {
        let root = std::env::current_exe().unwrap();
        let asset = AssetPath::new("assets/images/sky.png").unwrap();
        let error = check_paths(&root, "scenes/main.scn", [asset]).unwrap_err();
        assert!(matches!(error, ProjectError::Io { .. }));
    }

    #[test]
    fn a_missing_file_reports_its_document_and_asset_path() {
        let root = std::env::current_exe().unwrap();
        let root = root.parent().unwrap();
        let asset = AssetPath::new("assets/does-not-exist.png#part").unwrap();
        let error = check_paths(root, "prefabs/tree.pfb", [asset]).unwrap_err();
        assert!(matches!(
            error,
            ProjectError::MissingAsset { scene, path }
                if scene == "prefabs/tree.pfb" && path == "assets/does-not-exist.png#part"
        ));
    }
}
