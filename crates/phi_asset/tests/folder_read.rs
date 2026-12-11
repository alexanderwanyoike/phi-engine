#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::Path;

use phi_asset::{read_folder_asset, read_project_asset, AssetError, AssetPath};

#[test]
fn an_asset_folder_reader_reads_normal_files_without_a_game() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("folder_asset");
    let folder = root.join("assets/models");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("model.gltf"), b"model").unwrap();
    fs::create_dir_all(folder.join("directory.gltf")).unwrap();

    let path = AssetPath::new("assets/models/model.gltf").unwrap();
    assert_eq!(read_project_asset(&root, &path).unwrap(), b"model");
    let path = AssetPath::new("assets/model.gltf").unwrap();
    assert_eq!(read_folder_asset(&folder, &path).unwrap(), b"model");
    let missing = AssetPath::new("assets/models/missing.gltf").unwrap();
    assert!(matches!(
        read_project_asset(&root, &missing),
        Err(AssetError::Missing { .. })
    ));
    let directory = AssetPath::new("assets/directory.gltf").unwrap();
    assert!(read_folder_asset(&folder, &directory).is_err());
}
