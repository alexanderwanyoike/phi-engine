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

fn load_fixture(root: serde_json::Value, bin: Vec<u8>) -> AssetServer {
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(phi_scene::GltfLoader);
    server
}

#[test]
fn missing_normals_are_flat_across_shared_vertices() {
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(4, &[0, 1, 2, 1, 0, 3]);
    root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap()
        .remove("NORMAL");
    bin[36..48].copy_from_slice(
        &[0.0_f32, 0.0, 1.0]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    root["accessors"][0]["max"] = serde_json::json!([1, 1, 1]);
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    let assets = server.assets::<Mesh>();
    let mesh = assets.get(handle).unwrap();
    assert_eq!(mesh.indices, [0, 1, 2, 3, 4, 5]);
    assert_eq!(mesh.positions.len(), 6);
    assert_eq!(mesh.normals[..3], [[0.0, 0.0, 1.0]; 3]);
    assert_eq!(mesh.normals[3..], [[0.0, 1.0, 0.0]; 3]);
    assert_eq!(mesh.bounds, (glam::Vec3::ZERO, glam::Vec3::ONE));
}

#[test]
fn unindexed_primitive_gets_sequential_indices() {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["meshes"][0]["primitives"][0]
        .as_object_mut()
        .unwrap()
        .remove("indices");
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    assert_eq!(
        server.assets::<Mesh>().get(handle).unwrap().indices,
        [0, 1, 2]
    );
}

#[test]
fn default_and_explicit_scenes_keep_depth_first_nodes() {
    use phi_scene::Model;
    use serde_json::json;
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["scenes"] = json!([{"nodes": [3]}, {"nodes": [0]}]);
    root["scene"] = json!(1);
    root["nodes"] = json!([
        {"name": "Root", "children": [2,1], "translation": [1,2,3]},
        {"name": "Last"},
        {"name": "First", "mesh": 0, "scale": [2,3,4], "rotation": [0,1,0,0]},
        {"name": "Other"}
    ]);
    let mut server = load_fixture(root, bin);
    let model = server.load::<Model>(FILE).unwrap();
    let alternate = server.load::<Model>(&format!("{FILE}#Scene0")).unwrap();
    let explicit = server.load::<Model>(&format!("{FILE}#Scene1")).unwrap();
    server.poll();
    let assets = server.assets::<Model>();
    let nodes = assets.get(model).unwrap().nodes();
    assert_eq!(
        nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(),
        ["Root", "First", "Last"]
    );
    assert_eq!(
        nodes.iter().map(|n| n.parent).collect::<Vec<_>>(),
        [None, Some(0), Some(0)]
    );
    assert_eq!(nodes[0].transform.position, glam::Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(nodes[1].transform.scale, glam::Vec3::new(2.0, 3.0, 4.0));
    assert_eq!(
        nodes[1].transform.rotation,
        glam::Quat::from_xyzw(0.0, 1.0, 0.0, 0.0)
    );
    assert_eq!(nodes[1].primitives[0].mesh.to_string(), MESH);
    assert_eq!(assets.get(explicit), assets.get(model));
    assert_eq!(assets.get(alternate).unwrap().nodes()[0].name, "Other");
    let unknown = server.load::<Model>(&format!("{FILE}#Scene4")).unwrap();
    assert!(matches!(
        server.handle_state(unknown),
        Some(LoadState::Failed(
            phi_asset::AssetError::UnknownLabel { .. }
        ))
    ));
}

#[test]
fn external_buffers_and_images_are_read_before_the_model_is_ready() {
    use phi_scene::Model;
    use serde_json::json;
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["buffers"][0]["uri"] = json!("mesh%20data.bin");
    root["images"] = json!([{"uri": "../textures/paint.png"}]);
    let file = "assets/models/test.gltf";
    let reader = MemoryReader::default();
    reader
        .insert(file, serde_json::to_vec(&root).unwrap())
        .unwrap();
    reader.insert("assets/models/mesh data.bin", bin).unwrap();
    reader.insert("assets/textures/paint.png", vec![1]).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(phi_scene::GltfLoader);
    let handle = server.load::<Model>(file).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Loading));
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mesh = server
        .load::<Mesh>(&format!("{file}#Mesh0/Primitive0"))
        .unwrap();
    assert_eq!(
        server.assets::<Mesh>().get(mesh).unwrap().indices,
        [0, 1, 2]
    );
}

#[test]
fn a_data_uri_buffer_needs_no_external_file() {
    use base64::prelude::{Engine, BASE64_STANDARD};
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["buffers"][0]["uri"] = serde_json::json!(format!(
        "data:application/octet-stream;base64,{}",
        BASE64_STANDARD.encode(bin)
    ));
    let file = "assets/models/test.gltf";
    let reader = MemoryReader::default();
    reader
        .insert(file, serde_json::to_vec(&root).unwrap())
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(phi_scene::GltfLoader);
    let mesh = server
        .load::<Mesh>(&format!("{file}#Mesh0/Primitive0"))
        .unwrap();
    server.poll();
    assert_eq!(server.handle_state(mesh), Some(LoadState::Ready));
    assert_eq!(
        server.assets::<Mesh>().get(mesh).unwrap().indices,
        [0, 1, 2]
    );
}

#[test]
fn required_draco_is_named_in_the_error() {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["extensionsUsed"] = serde_json::json!(["KHR_draco_mesh_compression"]);
    root["extensionsRequired"] = root["extensionsUsed"].clone();
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    assert_eq!(
        server.handle_state(handle),
        Some(LoadState::Failed(
            phi_asset::AssetError::UnsupportedExtension {
                path: FILE.into(),
                extension: "KHR_draco_mesh_compression".into()
            }
        ))
    );
}

#[test]
fn nontriangle_primitive_reports_its_label() {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["meshes"][0]["primitives"][0]["mode"] = serde_json::json!(1);
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    assert!(
        matches!(server.handle_state(handle), Some(LoadState::Failed(phi_asset::AssetError::Parse {path, ..})) if path == MESH)
    );
}

#[test]
fn unsupported_parts_warn_once_and_the_mesh_still_loads() {
    use serde_json::json;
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

    let (mut root, mut bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    let offset = bin.len();
    bin.extend([0.0_f32, 1.0, 2.0].into_iter().flat_map(f32::to_le_bytes));
    root["buffers"][0]["byteLength"] = json!(bin.len());
    root["bufferViews"]
        .as_array_mut()
        .unwrap()
        .push(json!({"buffer": 0, "byteOffset": offset, "byteLength": 12}));
    root["accessors"].as_array_mut().unwrap().push(json!({"bufferView": 3, "componentType": 5126, "count": 3, "type": "SCALAR", "min": [0], "max": [2]}));
    root["nodes"] = json!([{"mesh": 0, "children": [1]}, {"camera": 0}]);
    root["skins"] = json!([{"joints": [1]}]);
    root["animations"] = json!([
        {"channels": [{"sampler": 0, "target": {"node": 1, "path": "translation"}}, {"sampler": 1, "target": {"node": 0, "path": "weights"}}], "samplers": [{"input": 3, "output": 0}, {"input": 3, "output": 3}]}
    ]);
    root["cameras"] = json!([{"type": "perspective", "perspective": {"yfov": 1.0, "znear": 0.1}}]);
    root["meshes"][0]["primitives"][0]["targets"] = json!([{"POSITION": 0}]);
    root["extensionsUsed"] = json!(["KHR_lights_punctual"]);
    let mut server = load_fixture(root, bin);
    let log = Arc::new(Mutex::new(Vec::new()));
    let output = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    let handle = server.load::<Mesh>(MESH).unwrap();
    tracing::subscriber::with_default(subscriber, || {
        server.poll();
        assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
        server.reload(phi_asset::AssetPath::new(FILE).unwrap().file());
        server.poll();
        assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    });
    let logs = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    for warning in ["cameras", "morph targets", "KHR_lights_punctual"] {
        assert_eq!(logs.matches(warning).count(), 1, "{logs}");
    }
    assert!(logs.contains(FILE));
    assert!(!logs.contains("glTF skins are not supported"), "{logs}");
    assert!(
        !logs.contains("glTF animations are not supported"),
        "{logs}"
    );
}

#[test]
fn empty_accessor_fails_the_load() {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["accessors"][0]["count"] = serde_json::json!(0);
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    assert!(matches!(
        server.handle_state(handle),
        Some(LoadState::Failed(phi_asset::AssetError::Parse { .. }))
    ));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn desktop_loads_a_glb_from_the_project_folder() {
    use phi_asset::{AssetPath, DirReader};
    use phi_scene::Model;
    use std::time::Duration;
    let root_dir = std::env::temp_dir().join(format!("phi-gltf-loader-{}", std::process::id()));
    let path = root_dir.join(FILE);
    let (root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(DirReader::new(&root_dir).unwrap());
    server.add_loader(phi_scene::GltfLoader);
    let model = server.load::<Model>(FILE).unwrap();
    let mesh = server.load::<Mesh>(MESH).unwrap();
    let result = server.wait_ready(
        &[AssetPath::new(FILE).unwrap(), AssetPath::new(MESH).unwrap()],
        Duration::from_secs(5),
    );
    std::fs::remove_dir_all(root_dir).unwrap();
    result.unwrap();
    assert_eq!(
        server.assets::<Model>().get(model).unwrap().nodes().len(),
        1
    );
    assert_eq!(
        server.assets::<Mesh>().get(mesh).unwrap().indices,
        [0, 1, 2]
    );
}

#[test]
fn flat_normals_discard_the_supplied_tangents() {
    use serde_json::json;
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    let offset = bin.len();
    for _ in 0..3 {
        bin.extend(
            [1.0_f32, 0.0, 0.0, 1.0]
                .into_iter()
                .flat_map(f32::to_le_bytes),
        );
    }
    root["buffers"][0]["byteLength"] = json!(bin.len());
    root["bufferViews"]
        .as_array_mut()
        .unwrap()
        .push(json!({"buffer": 0, "byteOffset": offset, "byteLength": 48}));
    root["accessors"]
        .as_array_mut()
        .unwrap()
        .push(json!({"bufferView": 3, "componentType": 5126, "count": 3, "type": "VEC4"}));
    let attributes = root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap();
    attributes.remove("NORMAL");
    attributes.insert("TANGENT".into(), json!(3));
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    let assets = server.assets::<Mesh>();
    let mesh = assets.get(handle).unwrap();
    assert_eq!(mesh.normals, [[0.0, 0.0, 1.0]; 3]);
    assert!(mesh.tangents.is_none());
}

#[test]
fn matrix_nodes_preserve_zero_scale_axes() {
    use glam::{Mat4, Quat, Vec3};
    use phi_scene::Model;
    use serde_json::json;
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    let rotation = Quat::from_rotation_z(0.7) * Quat::from_rotation_x(0.4);
    let position = Vec3::new(1.0, 2.0, 3.0);
    let scales = [
        Vec3::new(-2.0, 3.0, 4.0),
        Vec3::new(0.0, 3.0, 4.0),
        Vec3::new(2.0, 0.0, -4.0),
        Vec3::new(2.0, 3.0, 0.0),
        Vec3::new(0.0, 0.0, -4.0),
        Vec3::new(0.0, 3.0, 0.0),
        Vec3::new(-2.0, 0.0, 0.0),
        Vec3::ZERO,
    ];
    let matrices =
        scales.map(|scale| Mat4::from_scale_rotation_translation(scale, rotation, position));
    root["nodes"] = json!(matrices.map(|matrix| json!({"matrix": matrix.to_cols_array()})));
    root["scenes"][0]["nodes"] = json!([0, 1, 2, 3, 4, 5, 6, 7]);
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Model>(FILE).unwrap();
    server.poll();
    let models = server.assets::<Model>();
    let nodes = models.get(handle).unwrap().nodes();
    for (node, matrix) in nodes.iter().zip(matrices) {
        assert!(
            node.transform.matrix().abs_diff_eq(matrix, 1e-5),
            "{:?}",
            node.transform
        );
        assert!(node.transform.rotation.is_normalized());
    }
}

#[test]
fn matrix_node_scales_do_not_overflow_or_underflow() {
    use glam::{Mat4, Vec3};
    use phi_scene::Model;
    use serde_json::json;

    for scale in [1e20_f32, 1e-24_f32] {
        let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
        let matrix = Mat4::from_scale(Vec3::new(scale, 1.0, 1.0));
        root["nodes"] = json!([{"matrix": matrix.to_cols_array()}]);
        let mut server = load_fixture(root, bin);
        let handle = server.load::<Model>(FILE).unwrap();
        server.poll();
        assert_eq!(
            server.handle_state(handle),
            Some(LoadState::Ready),
            "{scale}"
        );
        let models = server.assets::<Model>();
        let transform = models.get(handle).unwrap().nodes()[0].transform;
        assert!(
            (transform.scale.x / scale - 1.0).abs() < 1e-6,
            "{scale}: {transform:?}"
        );
        assert!(transform.rotation.is_normalized());
    }
}

#[test]
fn flat_normals_remain_unit_length_at_finite_extreme_scales() {
    use serde_json::json;

    for scale in [1e10_f32, 1e-12_f32] {
        let (mut root, mut bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
        root["meshes"][0]["primitives"][0]["attributes"]
            .as_object_mut()
            .unwrap()
            .remove("NORMAL");
        root["accessors"][0]["max"] = json!([scale, scale, 0.0]);
        for coordinate in bin[..36].chunks_exact_mut(4) {
            let value = f32::from_le_bytes(coordinate.try_into().unwrap()) * scale;
            coordinate.copy_from_slice(&value.to_le_bytes());
        }
        let mut server = load_fixture(root, bin);
        let handle = server.load::<Mesh>(MESH).unwrap();
        server.poll();
        let meshes = server.assets::<Mesh>();
        assert_eq!(
            meshes.get(handle).unwrap().normals,
            [[0.0, 0.0, 1.0]; 3],
            "{scale}"
        );
    }
}
