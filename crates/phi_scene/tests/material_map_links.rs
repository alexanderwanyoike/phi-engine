#[path = "gltf_fixture/glb.rs"]
mod glb;
#[path = "gltf_fixture/material_maps.rs"]
mod material_maps;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_scene::{GltfLoader, Image, MaterialFile};
use serde_json::json;

const FILE: &str = "assets/models/maps.glb";

#[test]
fn the_gltf_material_keeps_both_texture_labels() {
    let (root, bin) = material_maps::textured_quad();
    let reader = MemoryReader::default();
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let material = server
        .load::<MaterialFile>(&format!("{FILE}#Material0"))
        .unwrap();
    let base = server.load::<Image>(&format!("{FILE}#Texture0")).unwrap();
    let emissive = server.load::<Image>(&format!("{FILE}#Texture1")).unwrap();
    server.poll();
    for state in [
        server.handle_state(material),
        server.handle_state(base),
        server.handle_state(emissive),
    ] {
        assert_eq!(state, Some(LoadState::Ready));
    }
    let materials = server.assets::<MaterialFile>();
    let report = serde_json::to_value(&**materials.get(material).unwrap()).unwrap();
    assert_eq!(
        report["base_color_texture"],
        json!(format!("{FILE}#Texture0"))
    );
    assert_eq!(
        report["emissive_texture"],
        json!(format!("{FILE}#Texture1"))
    );
}
