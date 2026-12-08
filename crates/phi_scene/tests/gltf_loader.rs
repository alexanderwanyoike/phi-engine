mod gltf_fixture;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::App;
use phi_scene::{Mesh, ScenePlugin};

const FILE: &str = "assets/models/test.glb";
const MESH: &str = "assets/models/test.glb#Mesh0/Primitive0";

#[test]
fn glb_preserves_indices_above_u16() {
    let (root, bin) = gltf_fixture::indexed_mesh(70_000, &[69_996, 69_997, 69_998]);
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader));
    app.add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let meshes = server.assets::<Mesh>();
    let mesh = meshes.get(handle).unwrap();
    assert_eq!(mesh.positions.len(), 70_000);
    assert_eq!(mesh.indices, vec![69_996_u32, 69_997, 69_998]);
}
