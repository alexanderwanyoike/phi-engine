use phi_asset::AssetPath;

#[test]
fn game_material_and_shader_files_have_asset_kinds() {
    for path in ["assets/materials/stone.mat", "assets/shaders/stone.wesl"] {
        let path = AssetPath::new(path).unwrap();
        assert!(path.kind().is_ok(), "{path} must have an asset kind");
    }
}
