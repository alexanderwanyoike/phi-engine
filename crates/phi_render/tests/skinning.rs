#[path = "../../phi_scene/tests/gltf_fixture/posed_strip.rs"]
mod posed_strip;

use phi_asset::AssetServer;
use phi_core::{Color, Mat4, Quat, Transform3D, Vec3};
use phi_render::{FrameDesc, LightList};
use phi_scene::{Mesh, Mesh3D, PointLight, SkinnedMesh3D};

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
