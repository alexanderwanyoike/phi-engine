#[path = "gltf_fixture/skinned_mesh.rs"]
mod fixture;
#[path = "gltf_fixture/glb.rs"]
mod glb;
use phi_asset::{AssetServer, MemoryReader};
use phi_scene::{GltfLoader, Mesh};
use serde_json::Value;

const FILE: &str = "assets/models/strip.glb";
const MESH: &str = "assets/models/strip.glb#Mesh0/Primitive0";

fn load_fixture(root: Value, bin: Vec<u8>) -> AssetServer {
    let reader = MemoryReader::default();
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server
}

#[test]
fn weight_scaling_warns_once_with_the_changed_vertex_count() {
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

    let (root, mut bin) = fixture::skinned_mesh();
    let offset = root["bufferViews"][4]["byteOffset"].as_u64().unwrap() as usize;
    bin[offset..offset + 8]
        .copy_from_slice(&[2.0_f32.to_le_bytes(), 1.0_f32.to_le_bytes()].concat());
    let mut server = load_fixture(root, bin);
    let mesh = server.load::<Mesh>(MESH).unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let output = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        server.poll();
        server.reload(phi_asset::AssetPath::new(FILE).unwrap().file());
        server.poll();
    });
    let meshes = server.assets::<Mesh>();
    let weights = meshes.get(mesh).unwrap().weights.as_ref().unwrap();
    assert_eq!(weights[0], [2. / 3., 1. / 3., 0., 0.]);
    let log = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    assert_eq!(log.matches("Scaled bone weights").count(), 1, "{log}");
    assert!(log.contains("Vertex count: 1"), "{log}");
    assert!(!log.contains("skins are not supported"), "{log}");
}
