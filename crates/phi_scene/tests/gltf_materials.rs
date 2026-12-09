mod gltf_fixture;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_scene::{AlphaMode, GltfLoader, Material3D};
use serde_json::json;

const FILE: &str = "assets/models/material.glb";

#[test]
fn a_mask_material_preserves_its_cutoff() {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["materials"] = json!([{"alphaMode": "MASK", "alphaCutoff": 0.25}]);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server
        .load::<Material3D>(&format!("{FILE}#Material0"))
        .unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let materials = server.assets::<Material3D>();
    let material = materials.get(handle).unwrap();
    assert_eq!(material.alpha_mode, AlphaMode::Mask);
    assert_eq!(material.alpha_cutoff, 0.25);
    assert!(!material.double_sided);
}
