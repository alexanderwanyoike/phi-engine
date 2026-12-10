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

#[test]
fn texture_coordinate_set_one_warns_and_drops_the_link() {
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};
    struct Log(Arc<Mutex<Vec<u8>>>);
    impl Write for Log {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let (mut root, bin) = material_maps::textured_quad();
    root["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_1"] = json!(2);
    root["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(1);
    root["materials"][0]["emissiveTexture"]["texCoord"] = json!(1);
    let reader = MemoryReader::default();
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let material = server
        .load::<MaterialFile>(&format!("{FILE}#Material0"))
        .unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let output = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, || server.poll());
    let assets = server.assets::<MaterialFile>();
    let value = assets.get(material).unwrap();
    assert!(value.base_color_texture.is_none());
    assert!(value.emissive_texture.is_none());
    let log = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    assert!(
        log.contains("Material0 base colour texture uses texture coordinates 1"),
        "{log}"
    );
    assert!(
        log.contains("Material0 emissive texture uses texture coordinates 1"),
        "{log}"
    );
}
