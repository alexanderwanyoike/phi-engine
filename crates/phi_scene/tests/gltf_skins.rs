#[path = "gltf_fixture/skinned_mesh.rs"]
mod fixture;
#[path = "gltf_fixture/glb.rs"]
mod glb;

use phi_asset::{AssetError, AssetServer, LoadState, MemoryReader};
use phi_scene::{GltfLoader, Mesh};
use serde_json::{json, Value};

const FILE: &str = "assets/models/strip.glb";
const MESH: &str = "assets/models/strip.glb#Mesh0/Primitive0";

fn load_fixture(root: Value, bin: Vec<u8>) -> AssetServer {
    let reader = MemoryReader::default();
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server
}

fn expect_load_error(root: Value, bin: Vec<u8>, label: &str, message: &str) {
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    assert!(
        matches!(server.handle_state(handle), Some(LoadState::Failed(AssetError::Parse { path, cause, .. })) if path == label && cause.contains(message)),
        "{:?}",
        server.handle_state(handle)
    );
}

#[test]
fn skin_with_a_second_joint_or_weight_set_is_refused() {
    for (attribute, accessor) in [("JOINTS_1", 3), ("WEIGHTS_1", 4)] {
        let (mut root, bin) = fixture::skinned_mesh();
        root["meshes"][0]["primitives"][0]["attributes"][attribute] = json!(accessor);
        expect_load_error(root, bin, MESH, "8 bone weights for each vertex");
    }
}

fn skin_with_joint_count(count: usize) -> (Value, Vec<u8>) {
    let (mut root, bin) = fixture::skinned_mesh();
    root["skins"][0]
        .as_object_mut()
        .unwrap()
        .remove("inverseBindMatrices");
    let mut joints = vec![json!(3), json!(1)];
    for index in 4..(count + 2) {
        root["nodes"].as_array_mut().unwrap().push(json!({}));
        root["nodes"][2]["children"]
            .as_array_mut()
            .unwrap()
            .push(json!(index));
        joints.push(json!(index));
    }
    root["skins"][0]["joints"] = json!(joints);
    (root, bin)
}

#[test]
fn skin_with_more_than_256_joints_is_refused() {
    let (root, bin) = skin_with_joint_count(257);
    expect_load_error(root, bin, &format!("{FILE}#Skin0"), "256");
}

#[test]
fn skin_with_exactly_256_joints_loads() {
    use phi_scene::Skin;
    let (root, bin) = skin_with_joint_count(256);
    let mut server = load_fixture(root, bin);
    let skin = server.load::<Skin>(&format!("{FILE}#Skin0")).unwrap();
    server.poll();
    assert_eq!(server.handle_state(skin), Some(LoadState::Ready));
    let skins = server.assets::<Skin>();
    assert_eq!(skins.get(skin).unwrap().joints.len(), 256);
    assert_eq!(skins.get(skin).unwrap().inverse_binds.len(), 256);
}

#[test]
fn skin_without_joint_indices_is_refused() {
    let (mut root, bin) = fixture::skinned_mesh();
    root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap()
        .remove("JOINTS_0");
    expect_load_error(root, bin, MESH, "JOINTS_0");
}

#[test]
fn a_vertex_joint_index_outside_the_skin_is_refused() {
    let (root, mut bin) = fixture::skinned_mesh();
    let offset = root["bufferViews"][3]["byteOffset"].as_u64().unwrap() as usize;
    bin[offset..offset + 2].copy_from_slice(&2_u16.to_le_bytes());
    expect_load_error(root, bin, MESH, "joint index 2");
}

#[test]
fn loads_skin_attributes_inverse_binds_and_joint_boxes() {
    use glam::{Mat4, Vec3};
    use phi_scene::{Model, Skin};
    for (joint_type, weight_type) in [(5121, 5121), (5123, 5123), (5123, 5126)] {
        let (root, bin) = fixture::skinned_mesh_with_formats(joint_type, weight_type);
        let mut server = load_fixture(root, bin);
        let mesh = server.load::<Mesh>(MESH).unwrap();
        let skin = server.load::<Skin>(&format!("{FILE}#Skin0")).unwrap();
        let model = server.load::<Model>(FILE).unwrap();
        server.poll();
        let meshes = server.assets::<Mesh>();
        let mesh = meshes.get(mesh).unwrap();
        assert_eq!(mesh.joints.as_deref(), Some(&[[0, 1, 0, 0]; 12][..]));
        let weights = mesh.weights.as_ref().unwrap();
        assert_eq!(weights[..4], [[1., 0., 0., 0.]; 4]);
        assert_eq!(weights[4..6], [[0.5, 0.5, 0., 0.]; 2]);
        assert_eq!(weights[6..], [[0., 1., 0., 0.]; 6]);
        assert_eq!(
            mesh.joint_boxes,
            [
                (0, (Vec3::new(-0.5, 0., 0.), Vec3::new(0.5, 1., 0.))),
                (1, (Vec3::new(-0.5, 1., 0.), Vec3::new(0.5, 2.5, 0.))),
            ]
        );
        let skins = server.assets::<Skin>();
        let skin = skins.get(skin).unwrap();
        assert_eq!(skin.joints, [1, 2]);
        assert_eq!(
            skin.inverse_binds,
            [
                Mat4::IDENTITY,
                Mat4::from_translation(Vec3::new(0., -1., 0.))
            ]
        );
        let models = server.assets::<Model>();
        let model = models.get(model).unwrap();
        assert_eq!(model.skins[0].to_string(), format!("{FILE}#Skin0"));
        let nodes = model.nodes();
        assert_eq!(
            nodes
                .iter()
                .map(|node| node.name.as_str())
                .collect::<Vec<_>>(),
            ["Armature", "Root", "Tip", "Strip"]
        );
        assert_eq!(nodes[3].skin, Some(0));
        assert_eq!(nodes[2].skin, None);
    }
}

#[test]
fn a_skin_without_inverse_binds_uses_identity() {
    use phi_scene::Skin;
    let (mut root, bin) = fixture::skinned_mesh();
    root["skins"][0]
        .as_object_mut()
        .unwrap()
        .remove("inverseBindMatrices");
    let mut server = load_fixture(root, bin);
    let skin = server.load::<Skin>(&format!("{FILE}#Skin0")).unwrap();
    server.poll();
    assert_eq!(
        server.assets::<Skin>().get(skin).unwrap().inverse_binds,
        [glam::Mat4::IDENTITY; 2]
    );
}

#[test]
fn alternate_scenes_map_skin_joints_into_their_own_node_order() {
    use phi_scene::{Model, Skin};
    let (mut root, bin) = fixture::skinned_mesh();
    root["scenes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"nodes": [0, 2]}));
    let mut server = load_fixture(root, bin);
    let model = server.load::<Model>(&format!("{FILE}#Scene1")).unwrap();
    server.poll();
    let models = server.assets::<Model>();
    let model = models.get(model).unwrap();
    let skin_path = model.skins[model.nodes()[0].skin.unwrap()].to_string();
    let bone_names = model
        .nodes()
        .iter()
        .map(|node| node.name.clone())
        .collect::<Vec<_>>();
    let skin = server.load::<Skin>(&skin_path).unwrap();
    server.poll();
    let skins = server.assets::<Skin>();
    let skin = skins.get(skin).unwrap();
    assert_eq!(skin.joints, [2, 3]);
    assert_eq!(
        skin.joints
            .iter()
            .map(|&index| bone_names[index].as_str())
            .collect::<Vec<_>>(),
        ["Root", "Tip"]
    );
}

#[test]
fn vertex_expansion_keeps_joint_indices_and_weights() {
    let (mut root, bin) = fixture::skinned_mesh();
    root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap()
        .remove("NORMAL");
    let mut server = load_fixture(root, bin);
    let mesh = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    let meshes = server.assets::<Mesh>();
    let mesh = meshes.get(mesh).unwrap();
    assert_eq!(mesh.positions.len(), 30);
    let joints = mesh.joints.as_ref().unwrap();
    let weights = mesh.weights.as_ref().unwrap();
    assert_eq!(joints.len(), mesh.positions.len());
    assert_eq!(weights.len(), mesh.positions.len());
    for (index, position) in mesh.positions.iter().enumerate() {
        assert_eq!(joints[index], [0, 1, 0, 0]);
        let expected = match position[1] {
            y if y < 1.0 => [1., 0., 0., 0.],
            1.0 => [0.5, 0.5, 0., 0.],
            _ => [0., 1., 0., 0.],
        };
        assert_eq!(weights[index], expected);
    }
}

#[test]
fn each_spawned_primitive_uses_the_bone_entities_of_its_instance() {
    use phi_core::{Name, World};
    use phi_scene::{spawn_model, Children, Mesh3D, Model, ModelInstanceNode, SkinnedMesh3D};
    fn assert_copy<T: Copy>() {}
    assert_copy::<Mesh3D>();

    let (mut root, bin) = fixture::skinned_mesh();
    let primitive = root["meshes"][0]["primitives"][0].clone();
    root["meshes"][0]["primitives"]
        .as_array_mut()
        .unwrap()
        .push(primitive);
    let mut server = load_fixture(root, bin);
    let model = server.load::<Model>(FILE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(model), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    let instance: ModelInstanceNode = serde_json::from_value(json!({"model": FILE})).unwrap();
    let mut previous_joints = None;
    for _ in 0..2 {
        let root = spawn_model(&mut world, &instance, None).unwrap();
        let root_children = world.get_component::<Children>(root).unwrap().as_slice();
        let armature = root_children[0];
        let strip = root_children[1];
        let hip = world
            .get_component::<Children>(armature)
            .unwrap()
            .as_slice()[0];
        let tip = world.get_component::<Children>(hip).unwrap().as_slice()[0];
        assert_eq!(world.get_component::<Name>(hip).unwrap().0, "Root");
        assert_eq!(world.get_component::<Name>(tip).unwrap().0, "Tip");
        let primitives = world.get_component::<Children>(strip).unwrap().as_slice();
        assert_eq!(primitives.len(), 2);
        for &entity in primitives {
            assert!(world.get_component::<Mesh3D>(entity).is_some());
            let skinned = world.get_component::<SkinnedMesh3D>(entity).unwrap();
            assert_eq!(skinned.joints, [hip, tip]);
            let assets = world
                .get_resource::<AssetServer>()
                .unwrap()
                .assets::<phi_scene::Skin>();
            assert_eq!(assets.get(skinned.skin).unwrap().joints, [1, 2]);
        }
        assert_ne!(previous_joints, Some([hip, tip]));
        previous_joints = Some([hip, tip]);
    }
}

#[test]
fn a_skinned_single_primitive_can_precede_its_bones() {
    use phi_core::World;
    use phi_scene::{spawn_model, Children, Model, ModelInstanceNode, SkinnedMesh3D};

    let (mut root, bin) = fixture::skinned_mesh();
    root["scenes"] = json!([{"nodes": [0, 2]}]);
    let mut server = load_fixture(root, bin);
    let model = server.load::<Model>(FILE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(model), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    let instance: ModelInstanceNode = serde_json::from_value(json!({"model": FILE})).unwrap();
    let root = spawn_model(&mut world, &instance, None).unwrap();
    let root_children = world.get_component::<Children>(root).unwrap().as_slice();
    let strip = root_children[0];
    let armature = root_children[1];
    let hip = world
        .get_component::<Children>(armature)
        .unwrap()
        .as_slice()[0];
    let tip = world.get_component::<Children>(hip).unwrap().as_slice()[0];
    assert_eq!(
        world.get_component::<SkinnedMesh3D>(strip).unwrap().joints,
        [hip, tip]
    );
    assert!(world.get_component::<SkinnedMesh3D>(hip).is_none());
}

#[test]
fn integer_weights_must_use_normalized_values() {
    let (mut root, bin) = fixture::skinned_mesh_with_formats(5121, 5121);
    root["accessors"][4]["normalized"] = json!(false);
    expect_load_error(root, bin, MESH, "normalized");
}

#[test]
fn inverse_bind_accessor_can_contain_more_matrices_than_joints() {
    use phi_scene::Skin;
    let (mut root, mut bin) = fixture::skinned_mesh();
    bin.extend(
        glam::Mat4::IDENTITY
            .to_cols_array()
            .into_iter()
            .flat_map(f32::to_le_bytes),
    );
    root["buffers"][0]["byteLength"] = json!(bin.len());
    root["bufferViews"][5]["byteLength"] = json!(192);
    root["accessors"][5]["count"] = json!(3);
    let mut server = load_fixture(root, bin);
    let skin = server.load::<Skin>(&format!("{FILE}#Skin0")).unwrap();
    server.poll();
    assert_eq!(server.handle_state(skin), Some(LoadState::Ready));
    assert_eq!(
        server
            .assets::<Skin>()
            .get(skin)
            .unwrap()
            .inverse_binds
            .len(),
        2
    );
}

#[test]
fn split_tangent_vertices_keep_the_same_skin_data() {
    use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};

    let (mut root, mut bin) = fixture::skinned_mesh();
    let uv_offset = bin.len();
    let uv = (0..6).flat_map(|row| {
        let v = if row <= 2 {
            row as f32 * 0.5
        } else {
            (4 - row) as f32 * 0.5
        };
        [0.0_f32, v, 1.0, v]
    });
    bin.extend(uv.flat_map(f32::to_le_bytes));
    let image_offset = bin.len();
    let mut pixels = Vec::new();
    PngEncoder::new(&mut pixels)
        .write_image(&[128, 128, 255, 255], 1, 1, ExtendedColorType::Rgba8)
        .unwrap();
    bin.extend(&pixels);
    root["bufferViews"].as_array_mut().unwrap().extend([
        json!({"buffer": 0, "byteOffset": uv_offset, "byteLength": 96}),
        json!({"buffer": 0, "byteOffset": image_offset, "byteLength": pixels.len()}),
    ]);
    root["accessors"]
        .as_array_mut()
        .unwrap()
        .push(json!({"bufferView": 6, "componentType": 5126, "count": 12, "type": "VEC2"}));
    root["buffers"][0]["byteLength"] = json!(bin.len());
    root["images"] = json!([{"bufferView": 7, "mimeType": "image/png"}]);
    root["textures"] = json!([{"source": 0}]);
    root["materials"] = json!([{"normalTexture": {"index": 0}}]);
    root["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_0"] = json!(6);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);

    let mut server = load_fixture(root, bin);
    let mesh = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    assert_eq!(server.handle_state(mesh), Some(LoadState::Ready));
    let meshes = server.assets::<Mesh>();
    let mesh = meshes.get(mesh).unwrap();
    assert!(mesh.positions.len() > 12);
    let joints = mesh.joints.as_ref().unwrap();
    let weights = mesh.weights.as_ref().unwrap();
    assert_eq!(joints.len(), mesh.positions.len());
    assert_eq!(weights.len(), mesh.positions.len());
    for (vertex, position) in mesh.positions.iter().enumerate().skip(12) {
        let original = mesh.positions[..12]
            .iter()
            .position(|point| point == position)
            .unwrap();
        assert_eq!(joints[vertex], joints[original]);
        assert_eq!(weights[vertex], weights[original]);
    }
}

#[test]
fn a_joint_index_on_an_unused_source_vertex_is_checked_before_flat_normals() {
    let (mut root, mut bin) = fixture::skinned_mesh();
    root["accessors"][2]["count"] = json!(24);
    root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap()
        .remove("NORMAL");
    let offset = root["bufferViews"][3]["byteOffset"].as_u64().unwrap() as usize + 11 * 8;
    bin[offset..offset + 2].copy_from_slice(&2_u16.to_le_bytes());
    expect_load_error(root, bin, MESH, "joint index 2");
}

#[test]
fn a_model_with_a_missing_skin_cannot_partially_spawn() {
    use phi_asset::{AssetLoader, DependencyBytes, LoadContext};
    use phi_core::World;
    use phi_scene::{spawn_model, Model, ModelInstanceNode, SceneError};

    struct ModelLoader {
        model: Model,
        mesh: Mesh,
    }
    impl AssetLoader for ModelLoader {
        fn extensions(&self) -> &'static [&'static str] {
            &["glb"]
        }
        fn load(
            &self,
            _: &[u8],
            _: &DependencyBytes,
            context: &mut LoadContext,
        ) -> Result<(), AssetError> {
            context
                .add_label("Mesh0/Primitive0", self.mesh.clone())
                .unwrap();
            context.set_asset(self.model.clone());
            Ok(())
        }
    }

    let (root, bin) = fixture::skinned_mesh();
    let mut source = load_fixture(root, bin);
    let model = source.load::<Model>(FILE).unwrap();
    let mesh = source.load::<Mesh>(MESH).unwrap();
    source.poll();
    let mut model = (**source.assets::<Model>().get(model).unwrap()).clone();
    let mesh = (**source.assets::<Mesh>().get(mesh).unwrap()).clone();
    model.skins.clear();

    let reader = MemoryReader::default();
    reader.insert(FILE, Vec::new()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(ModelLoader { model, mesh });
    let handle = server.load::<Model>(FILE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    let existing = world.spawn();
    let instance: ModelInstanceNode = serde_json::from_value(json!({"model": FILE})).unwrap();
    assert!(matches!(
        spawn_model(&mut world, &instance, None),
        Err(SceneError::PreparedModelMismatch(_))
    ));
    assert_eq!(world.entities(), [existing]);
}
