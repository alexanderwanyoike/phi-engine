#[path = "../../phi_scene/tests/gltf_fixture/posed_strip.rs"]
mod posed_strip;

use phi_asset::AssetServer;
use phi_core::{Color, Mat4, Quat, Transform3D, Vec3};
use phi_render::{FrameDesc, LightList};
use phi_scene::{Mesh, Mesh3D, PointLight, SkinnedMesh3D};

#[test]
fn two_fabric_panels_deform_the_bounds_and_reset_all_joints_on_teleport() {
    use phi_core::App;
    use phi_render::RenderPlugin;
    use phi_scene::ScenePlugin;
    use serde_json::json;

    let (mut gltf, mut bytes) = posed_strip::mesh::skinned_mesh();
    let mut nodes = vec![gltf["nodes"][0].clone()];
    let mut binds = Vec::new();
    let mut positions = Vec::new();
    for panel in 0..2 {
        for i in 0..93 {
            let p = Vec3::new(
                panel as f32 + (i % 3) as f32 * 0.04,
                1.0,
                (i / 3) as f32 * (0.025 + panel as f32 * 0.01),
            );
            nodes.push(json!({"name": format!("Fabric_{panel}_{i}"), "translation": p.to_array()}));
            binds.extend(Mat4::from_translation(-p).to_cols_array());
            positions.push(p);
        }
    }
    gltf["nodes"] = json!(nodes);
    gltf["scenes"][0]["nodes"] = json!((0..187).collect::<Vec<_>>());
    gltf["skins"][0] = json!({"joints": (1..187).collect::<Vec<_>>(), "inverseBindMatrices": 5});
    let start = |i: usize| gltf["bufferViews"][i]["byteOffset"].as_u64().unwrap() as usize;
    let joints = start(3);
    let weights = start(4);
    let bind_offset = start(5);
    for (v, j) in [0_u16, 2, 45, 47, 90, 92, 93, 95, 138, 140, 183, 185]
        .into_iter()
        .enumerate()
    {
        let offset = joints + v * 8;
        bytes[offset..offset + 8].fill(0);
        bytes[offset..offset + 2].copy_from_slice(&j.to_le_bytes());
        let offset = weights + v * 16;
        bytes[offset..offset + 16].fill(0);
        bytes[offset..offset + 4].copy_from_slice(&1.0_f32.to_le_bytes());
        for (k, value) in positions[j as usize].to_array().into_iter().enumerate() {
            let offset = v * 12 + k * 4;
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
    }
    gltf["accessors"][0]["min"] = json!([0, 1, 0]);
    gltf["accessors"][0]["max"] = json!([1.08, 1, 1.05]);
    bytes.truncate(bind_offset);
    bytes.extend(binds.into_iter().flat_map(f32::to_le_bytes));
    gltf["buffers"][0]["byteLength"] = json!(bytes.len());
    gltf["bufferViews"][5]["byteLength"] = json!(bytes.len() - bind_offset);
    gltf["accessors"][5]["count"] = json!(186);
    let mut app = App::new();
    app.world = posed_strip::strip_world_from_glb(posed_strip::glb::glb(gltf, bytes));
    app.add_plugin(ScenePlugin).add_plugin(RenderPlugin);
    for _ in 0..120 {
        app.tick(1.0 / 60.0);
    }
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    assert!(frame.meshes[0].skin.unwrap().world_box.0.y < 0.4);
    let tip = |i: usize| frame.joint_matrices[i].w_axis.y;
    for i in [90, 92] {
        assert!(tip(i) < -0.5);
        assert!(tip(i + 93) < tip(i) - 0.15);
    }
    let root = app.world.query::<SkinnedMesh3D>()[0].1.model_root;
    let shift = Vec3::X * 40.0;
    app.world
        .get_component_mut::<Transform3D>(root)
        .unwrap()
        .position += shift;
    app.tick(1.0 / 144.0);
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    assert_eq!(frame.joint_matrices.len(), 186);
    for joint in &frame.joint_matrices {
        assert!(joint.abs_diff_eq(Mat4::from_translation(shift), 0.00001));
    }
}

#[test]
fn local_lights_use_the_posed_world_box_not_the_rest_box() {
    let mut world = posed_strip::strip_world(false);
    let posed = world.spawn();
    world.insert_component(posed, Transform3D::from_xyz(-1.4, 1.0, 0.0));
    world.insert_component(posed, PointLight::new(Color::WHITE, 1.0, 0.15));
    let rest = world.spawn();
    world.insert_component(rest, Transform3D::from_xyz(0.25, 2.4, 0.0));
    world.insert_component(rest, PointLight::new(Color::WHITE, 1.0, 0.15));
    let frame = FrameDesc::extract(&world);
    let lists = LightList::for_frame(&frame);
    let indices = lists[0].indices();
    assert_eq!(indices.len(), 1);
    assert_eq!(
        frame.local_light(usize::from(indices[0])).unwrap().position,
        Vec3::new(-1.4, 1.0, 0.0),
    );
}

#[test]
fn vertices_follow_the_weighted_joint_matrices_instead_of_a_mesh_node_transform() {
    let world = posed_strip::strip_world(false);
    let server = world.get_resource::<AssetServer>().unwrap();
    let mesh = world.query::<Mesh3D>()[0].1;
    let phi_scene::MeshSource3D::Asset(handle) = mesh.source else {
        panic!("expected an asset mesh")
    };
    let assets = server.assets::<Mesh>();
    let asset = assets.get(handle).unwrap();
    let joints = [
        Mat4::IDENTITY,
        Mat4::from_translation(Vec3::Y)
            * Mat4::from_quat(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
            * Mat4::from_translation(Vec3::NEG_Y),
    ];
    let vertices = phi_render::skin_vertices(asset, &joints).unwrap();
    for (&actual, expected) in vertices.positions.iter().zip(posed_strip::BENT_POSITIONS) {
        assert!(
            actual.abs_diff_eq(Vec3::from_array(expected), 0.00001),
            "{actual:?} != {expected:?}"
        );
    }
    for normal in vertices.normals {
        assert!(normal.abs_diff_eq(Vec3::Z, 0.00001));
    }
}

#[test]
fn extract_uses_joint_world_matrices_and_a_posed_world_box() {
    let world = posed_strip::strip_world(false);
    let frame = FrameDesc::extract(&world);
    assert_eq!(frame.meshes.len(), 1);
    let mesh = frame.meshes[0];
    assert_eq!(mesh.transform, Mat4::IDENTITY);
    let skin = mesh.skin.unwrap();
    assert_eq!(skin.first_joint, 0);
    assert_eq!(skin.joint_count, 2);
    assert_eq!(frame.joint_matrices.len(), 2);
    assert!(frame.joint_matrices[0].abs_diff_eq(Mat4::IDENTITY, 0.00001));
    let expected_tip = Mat4::from_translation(Vec3::Y)
        * Mat4::from_quat(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
        * Mat4::from_translation(Vec3::NEG_Y);
    assert!(frame.joint_matrices[1].abs_diff_eq(expected_tip, 0.00001));
    let (min, max) = skin.world_box;
    assert!(min.abs_diff_eq(Vec3::new(-1.5, 0.0, 0.0), 0.00001));
    assert!(max.abs_diff_eq(Vec3::new(0.5, 1.5, 0.0), 0.00001));
}

#[test]
fn hidden_or_unavailable_bones_do_not_leave_a_joint_matrix_range() {
    let mut world = posed_strip::strip_world(false);
    let entity = world.query::<SkinnedMesh3D>()[0].0;
    world.get_component_mut::<Mesh3D>(entity).unwrap().visible = false;
    let frame = FrameDesc::extract(&world);
    assert!(frame.meshes.is_empty());
    assert!(frame.joint_matrices.is_empty());
    world.get_component_mut::<Mesh3D>(entity).unwrap().visible = true;
    let tip = world.get_component::<SkinnedMesh3D>(entity).unwrap().joints[1];
    world.remove_component::<Transform3D>(tip);
    let frame = FrameDesc::extract(&world);
    assert!(frame.meshes.is_empty());
    assert!(frame.joint_matrices.is_empty());
}

#[test]
fn each_visible_skin_has_its_own_range() {
    use phi_scene::{spawn_model, ModelInstanceNode};
    use serde_json::json;
    let mut world = posed_strip::strip_world(false);
    let instance: ModelInstanceNode = serde_json::from_value(
        json!({"model": posed_strip::STRIP_PATH, "transform3d": {"position": [5, 0, 0]}}),
    )
    .unwrap();
    spawn_model(&mut world, &instance, None).unwrap();
    let frame = FrameDesc::extract(&world);
    let skins: Vec<_> = frame.meshes.iter().map(|mesh| mesh.skin.unwrap()).collect();
    assert_eq!(skins.len(), 2);
    assert_eq!(frame.joint_matrices.len(), 4);
    assert_eq!(skins[0].first_joint, 0);
    assert_eq!(skins[1].first_joint, 2);
    assert_eq!(skins[0].joint_count, 2);
    assert_eq!(skins[1].joint_count, 2);
    let moved = skins.iter().find(|skin| skin.world_box.0.x > 4.0).unwrap();
    let bent = skins.iter().find(|skin| skin.world_box.0.x < 0.0).unwrap();
    assert!(frame.joint_matrices[moved.first_joint as usize]
        .abs_diff_eq(Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0)), 0.00001));
    assert!(frame.joint_matrices[bent.first_joint as usize].abs_diff_eq(Mat4::IDENTITY, 0.00001));
}

#[test]
fn normals_use_the_inverse_transpose_of_the_blended_matrix() {
    let world = posed_strip::strip_world(false);
    let server = world.get_resource::<AssetServer>().unwrap();
    let mesh = world.query::<Mesh3D>()[0].1;
    let phi_scene::MeshSource3D::Asset(handle) = mesh.source else {
        panic!("expected an asset mesh")
    };
    let assets = server.assets::<Mesh>();
    let mut asset = assets.get(handle).unwrap().as_ref().clone();
    asset
        .normals
        .fill(Vec3::new(1.0, 1.0, 0.0).normalize().to_array());
    let joints = [Mat4::from_scale(Vec3::new(2.0, 1.0, 1.0)), Mat4::IDENTITY];
    let vertices = phi_render::skin_vertices(&asset, &joints).unwrap();
    assert!(vertices.normals[0].abs_diff_eq(Vec3::new(0.5, 1.0, 0.0).normalize(), 0.00001));
    assert!(vertices.normals[4].abs_diff_eq(Vec3::new(2.0 / 3.0, 1.0, 0.0).normalize(), 0.00001));
    assert!(phi_render::skin_vertices(&asset, &joints[..1]).is_err());
    asset.weights = None;
    assert!(phi_render::skin_vertices(&asset, &joints).is_err());
}

#[test]
fn a_skin_range_past_the_frame_end_returns_an_error() {
    let frame = FrameDesc::extract(&posed_strip::strip_world(false));
    let mut skin = frame.meshes[0].skin.unwrap();
    skin.first_joint = 1;
    assert_eq!(
        skin.matrices(&frame.joint_matrices),
        Err(phi_render::SkinningError::InvalidRange {
            first_joint: 1,
            joint_count: 2,
        })
    );
}

#[test]
fn the_model_root_sets_skin_winding_even_when_the_mesh_node_is_reparented() {
    use phi_scene::{set_parent, KeepTransform, ModelInstance};
    let mut world = posed_strip::strip_world(false);
    let root = world.query::<ModelInstance>()[0].0;
    world
        .get_component_mut::<Transform3D>(root)
        .unwrap()
        .scale
        .x = -1.0;
    let mesh = world.query::<SkinnedMesh3D>()[0].0;
    set_parent(&mut world, mesh, None, KeepTransform::Local).unwrap();
    let frame = FrameDesc::extract(&world);
    assert_eq!(frame.meshes.len(), 1);
    assert!(frame.meshes[0].mirrored());
}
