#[path = "skin_reload_fixture/mod.rs"]
mod fixture;

use fixture::{mesh, placed, reload, FILE};
use phi_render::FrameDesc;
use phi_scene::spawn_model;
use serde_json::json;

#[test]
fn a_changed_skin_binding_needs_a_new_scene_placement() {
    for joints in [json!([1, 3]), json!([3, 1, 2])] {
        let (root, bin) = mesh::skinned_mesh();
        let (mut world, reader, instance) = placed(&root, &bin);
        assert_eq!(FrameDesc::extract(&world).meshes.len(), 1);

        let mut changed = root;
        changed["skins"][0]["joints"] = joints;
        changed["skins"][0]
            .as_object_mut()
            .unwrap()
            .remove("inverseBindMatrices");
        reload(&mut world, &reader, changed, bin);

        let log = phi_test_log::log_text(|| {
            for _ in 0..3 {
                let frame = FrameDesc::extract(&world);
                assert!(frame.meshes.is_empty());
                assert!(frame.joint_matrices.is_empty());
            }
        });
        assert_eq!(log.matches("next scene load").count(), 1, "{log}");
        assert!(log.contains(FILE), "{log}");

        spawn_model(&mut world, &instance, None).unwrap();
        let frame = FrameDesc::extract(&world);
        assert_eq!(frame.meshes.len(), 1);
    }
}
