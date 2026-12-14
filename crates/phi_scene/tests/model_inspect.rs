#[path = "gltf_fixture/animation.rs"]
mod animation;
#[path = "gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "gltf_fixture/glb.rs"]
mod glb;
#[path = "gltf_fixture/material_maps.rs"]
mod material_maps;
#[path = "gltf_fixture/skinned_mesh.rs"]
mod skin;
#[path = "gltf_fixture/inspection.rs"]
mod warning_fixture;

use phi_asset::AssetPath;
use phi_scene::{inspect_gltf, inspect_gltf_with_reader, ModelInterpolationReport};
use serde_json::json;

const FILE: &str = "assets/models/model.glb";

#[test]
fn inspection_reports_each_preparation_warning() {
    let (root, bin) = warning_fixture::model_with_inspect_warnings();
    let report = inspect_gltf(&glb::glb(root, bin), FILE).unwrap();
    assert_eq!(report.skins.len(), 2);
    assert_eq!(report.skins[0].root.as_ref().unwrap().name, "Armature");
    let scale = report.skins[0].root_scale.unwrap();
    assert!(scale.iter().all(|value| (*value - 0.01).abs() < 0.000001));
    assert_eq!(report.meshes[0].changed_weights, 1);
    let clip = &report.clips[0];
    assert_eq!(clip.name, "Animation0");
    assert_eq!(clip.keys, 4);
    assert!((clip.fps.unwrap() - 30.0).abs() < 0.0001);
    assert_eq!(clip.interpolation, [ModelInterpolationReport::Step]);
    assert_eq!(clip.root_motion.len(), 2);
    assert!(clip
        .root_motion
        .iter()
        .all(|motion| (motion.distance - 2.8).abs() < 0.000001));
    let warnings = report.warnings.join("\n");
    for expected in [
        "the file has 2 skins",
        "scale of 0.01",
        "2 joints have the name Root",
        "Vertex count: 1",
        "Animation0 has no name",
        "STEP keys at 30 fps",
        "root bone Root moves 2.80 m",
        "Animation0 (Skin0): the root bone Root moves 2.80 m",
        "Animation0 (Skin1): the root bone Root moves 2.80 m",
    ] {
        assert!(
            warnings.to_lowercase().contains(&expected.to_lowercase()),
            "{expected} missing in {warnings}"
        );
    }
}

#[test]
fn root_motion_uses_the_world_space_and_cubic_key_values() {
    let (mut root, mut bin) = skin::skinned_mesh();
    root["nodes"][2]["scale"] = json!([2, 1, 2]);
    root["nodes"][2]["rotation"] = json!([0.0, 0.70710677, 0.0, 0.70710677]);
    let clip = animation::add_animation(&mut root, Some("Travel"));
    animation::add_track(
        &mut root,
        &mut bin,
        clip,
        animation::Track {
            node: 3,
            property: "translation",
            interpolation: "CUBICSPLINE",
            times: &[0.0, 1.0],
            values: &[
                [9.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [9.0, 0.0, 0.0],
                [9.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [9.0, 0.0, 0.0],
            ],
        },
    );
    let report = inspect_gltf(&glb::glb(root, bin), FILE).unwrap();
    let clip = &report.clips[0];
    assert_eq!(clip.interpolation, [ModelInterpolationReport::CubicSpline]);
    assert!((clip.root_motion[0].distance - 2.0).abs() < 0.000001);
}

#[test]
fn sparse_step_keys_do_not_give_a_dense_key_warning() {
    let (mut root, mut bin) = clip_only::clip_only();
    let clip = animation::add_animation(&mut root, Some("Hold"));
    animation::add_track(
        &mut root,
        &mut bin,
        clip,
        animation::Track {
            node: 0,
            property: "translation",
            interpolation: "STEP",
            times: &[0.0, 0.04, 1.0],
            values: &[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 2.0, 0.0]],
        },
    );
    let report = inspect_gltf(&glb::glb(root, bin), FILE).unwrap();
    assert!(report.meshes.is_empty());
    assert!(report.skins.is_empty());
    assert!(report.bones.iter().any(|node| node.name == "Tip"));
    assert_eq!(
        report.clips[0].interpolation,
        [ModelInterpolationReport::Step]
    );
    assert!(!report
        .warnings
        .iter()
        .any(|warning| warning.contains("STEP keys")));
    assert!(report
        .warnings
        .iter()
        .any(|warning| warning.contains("root bone Tip moves 1.00 m")));
    assert_eq!(report.clips[0].root_motion[0].joint, "Tip");
}

#[test]
fn a_clip_only_model_reports_root_motion_and_parent_scale() {
    let (mut root, mut bin) = clip_only::clip_only();
    root["nodes"][1]["scale"] = json!([0.01, 0.01, 0.01]);
    let clip = animation::add_animation(&mut root, Some("Travel"));
    for (node, values) in [
        (2, [[0.0, 0.0, 0.0], [280.0, 0.0, 0.0]]),
        (0, [[0.0, 1.0, 0.0], [500.0, 1.0, 0.0]]),
    ] {
        animation::add_track(
            &mut root,
            &mut bin,
            clip,
            animation::Track {
                node,
                property: "translation",
                interpolation: "LINEAR",
                times: &[0.0, 1.0],
                values: &values,
            },
        );
    }
    let report = inspect_gltf(&glb::glb(root, bin), FILE).unwrap();
    assert!(report.skins.is_empty());
    let motion = &report.clips[0].root_motion;
    assert_eq!(motion.len(), 1);
    assert_eq!(motion[0].joint, "Root");
    assert!((motion[0].distance - 2.8).abs() < 1e-5);
    let warnings = report.warnings.join("\n");
    assert!(
        warnings.contains("root bone Root moves 2.80 m"),
        "{warnings}"
    );
    assert!(
        warnings.contains("Armature has a scale of 0.01"),
        "{warnings}"
    );
}

#[test]
fn inspection_reads_external_buffers_but_not_images() {
    let (mut root, bin) = skin::skinned_mesh();
    root["buffers"][0]["uri"] = json!("strip.bin");
    root["images"] = json!([{"uri":"absent.png"}]);
    let path = AssetPath::new("assets/models/model.gltf").unwrap();
    let mut reads = Vec::new();
    let report =
        inspect_gltf_with_reader(&serde_json::to_vec(&root).unwrap(), &path, |dependency| {
            reads.push(dependency.to_string());
            Ok(bin.clone())
        })
        .unwrap();
    assert_eq!(reads, ["assets/models/strip.bin"]);
    assert_eq!(report.meshes[0].vertex_count, 12);
    assert_eq!(report.skins[0].joint_count, 2);
}

#[test]
fn inspection_reports_the_same_unsupported_skin_attribute_error() {
    let (mut root, bin) = skin::skinned_mesh();
    root["meshes"][0]["primitives"][0]["attributes"]["JOINTS_1"] = json!(3);
    let error = inspect_gltf(&glb::glb(root, bin), FILE)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("Mesh0/Primitive0")
            && error.contains("at most 4")
            && error.contains("8 bone weights for each vertex"),
        "{error}"
    );
}

#[test]
fn incomplete_binary_model_is_a_parse_error() {
    let error = inspect_gltf(b"glTF", FILE).unwrap_err().to_string();
    assert!(
        error.contains(FILE) && error.contains("header length"),
        "{error}"
    );
}

#[test]
fn a_nonunit_skeleton_local_scale_warns_even_when_its_parent_compensates() {
    let (mut root, bin) = skin::skinned_mesh();
    root["nodes"][2]["scale"] = json!([0.01, 0.01, 0.01]);
    root["nodes"].as_array_mut().unwrap().push(json!({
        "name":"ScaleParent", "scale":[100,100,100], "children":[2]
    }));
    root["scenes"][0]["nodes"] = json!([4, 0]);
    let report = inspect_gltf(&glb::glb(root, bin), FILE).unwrap();
    let skin = &report.skins[0];
    assert!(skin
        .root_scale
        .unwrap()
        .iter()
        .all(|scale| (*scale - 0.01).abs() < 0.000001));
    assert!(skin
        .root_world_scale
        .unwrap()
        .iter()
        .all(|scale| (*scale - 1.0).abs() < 0.000001));
    assert!(report
        .warnings
        .iter()
        .any(|warning| warning.contains("skeleton root Armature has a scale of 0.01")));
}

#[test]
fn a_skeleton_inherits_a_nonunit_world_scale_from_its_parent() {
    let (mut root, bin) = skin::skinned_mesh();
    root["nodes"].as_array_mut().unwrap().push(json!({
        "name":"ScaleParent", "scale":[0.01,0.01,0.01], "children":[2]
    }));
    root["scenes"][0]["nodes"] = json!([4, 0]);
    let report = inspect_gltf(&glb::glb(root, bin), FILE).unwrap();
    let skin = &report.skins[0];
    assert_eq!(skin.root_scale, Some([1.0; 3]));
    assert!(skin
        .root_world_scale
        .unwrap()
        .iter()
        .all(|scale| (*scale - 0.01).abs() < 0.000001));
    assert!(report
        .warnings
        .iter()
        .any(|warning| warning.contains("skeleton root Armature has a world scale of 0.01")));
}

#[test]
fn a_rigid_animated_mesh_has_no_clip_only_skeleton_warnings() {
    let (mut root, mut bin) = material_maps::textured_quad();
    root["nodes"][0]["name"] = json!("Door");
    root["nodes"][0]["scale"] = json!([0.5, 0.5, 0.5]);
    let clip = animation::add_animation(&mut root, Some("Open"));
    animation::add_track(
        &mut root,
        &mut bin,
        clip,
        animation::Track {
            node: 0,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0]],
        },
    );
    animation::add_track(
        &mut root,
        &mut bin,
        clip,
        animation::Track {
            node: 0,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0; 3], [1.0, 0.0, 0.0]],
        },
    );
    let report = inspect_gltf(&glb::glb(root, bin), FILE).unwrap();
    assert!(report.skins.is_empty());
    assert_eq!(report.clips[0].name, "Open");
    let warnings = report.warnings.join("\n");
    assert!(!warnings.contains("Clip-only skeleton"), "{warnings}");
    assert!(
        !warnings.contains("Make locomotion clips in place"),
        "{warnings}"
    );
    assert!(report.clips[0].root_motion.is_empty());
}
