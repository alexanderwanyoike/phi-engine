use phi_asset::{AssetKind, AssetPath};

#[test]
fn game_material_and_shader_files_have_asset_kinds() {
    for (path, kind) in [
        ("assets/materials/stone.mat", AssetKind::Material),
        ("assets/shaders/stone.wesl", AssetKind::Shader),
    ] {
        let path = AssetPath::new(path).unwrap();
        assert_eq!(path.kind(), Ok(kind), "{path}");
    }
}
