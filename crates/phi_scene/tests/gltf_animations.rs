#[path = "gltf_fixture/animation.rs"]
mod animation_fixture;
#[path = "gltf_fixture/glb.rs"]
mod glb;
#[path = "gltf_fixture/skinned_mesh.rs"]
mod skin_fixture;

use animation_fixture::{add_animation, add_track, Track};
use phi_asset::{AssetError, AssetServer, LoadState, MemoryReader};
use phi_core::{Name, Quat, Transform3D, Vec3, World};
use phi_scene::{
    spawn_model, AnimationClip, AnimationTarget, Animator, BonePathId, GltfLoader, Interpolation,
    Model, ModelInstanceNode,
};
use serde_json::{json, Value};

const FILE: &str = "assets/models/strip.glb";
const CLIP: &str = "assets/models/strip.glb#Animation0";
const MOVES: &str = "assets/models/moves.glb";

fn tip_path() -> BonePathId {
    BonePathId::from_names(["Armature", "Root", "Tip"])
}

fn server_with(root: Value, bin: Vec<u8>) -> AssetServer {
    let reader = MemoryReader::default();
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server
}

fn translation_track<'a>(
    node: usize,
    interpolation: &'a str,
    times: &'a [f32],
    values: &'a [[f32; 3]],
) -> Track<'a, 3> {
    Track {
        node,
        property: "translation",
        interpolation,
        times,
        values,
    }
}

#[test]
fn linear_animation_loads_as_one_clip_with_the_file_times_and_values() {
    let (mut root, mut bin) = skin_fixture::skinned_mesh();
    let animation = add_animation(&mut root, Some("Bend"));
    add_track(
        &mut root,
        &mut bin,
        animation,
        translation_track(
            1,
            "LINEAR",
            &[0.0, 1.5],
            &[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
        ),
    );
    let turns = [
        [0.0, 0.0, 0.0, 1.0],
        [
            0.0,
            0.0,
            std::f32::consts::FRAC_1_SQRT_2,
            std::f32::consts::FRAC_1_SQRT_2,
        ],
    ];
    add_track(
        &mut root,
        &mut bin,
        animation,
        Track {
            node: 1,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, 2.0],
            values: &turns,
        },
    );
    let mut server = server_with(root, bin);
    let handle = server.load::<AnimationClip>(CLIP).unwrap();
    let model = server.load::<Model>(FILE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let assets = server.assets::<AnimationClip>();
    let clip = assets.get(handle).unwrap();
    assert_eq!(clip.name, "Bend");
    assert_eq!(clip.length, 2.0);
    assert_eq!(clip.tracks.len(), 1);
    let track = &clip.tracks[&tip_path()];
    assert_eq!(track.path, "Armature/Root/Tip");
    let translation = track.translation.as_ref().unwrap();
    assert_eq!(translation.times, [0.0, 1.5]);
    assert_eq!(translation.values, [Vec3::Y, Vec3::new(1.0, 1.0, 0.0)]);
    assert_eq!(translation.interpolation, Interpolation::Linear);
    let rotation = track.rotation.as_ref().unwrap();
    assert_eq!(rotation.times, [0.0, 2.0]);
    assert_eq!(rotation.values, turns.map(Quat::from_array));
    assert_eq!(rotation.interpolation, Interpolation::Linear);
    assert!(track.scale.is_none());
    let models = server.assets::<Model>();
    assert_eq!(models.get(model).unwrap().clips[0].0, "Bend");
    assert_eq!(models.get(model).unwrap().clips[0].1.to_string(), CLIP);
}

#[test]
fn step_and_cubic_spline_keep_the_file_values_and_interpolation() {
    let (mut root, mut bin) = animation_fixture::clip_only();
    let animation = add_animation(&mut root, Some("Move"));
    let cubic = [
        [0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [2.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
        [0.0, 0.0, 0.0],
    ];
    add_track(
        &mut root,
        &mut bin,
        animation,
        translation_track(0, "CUBICSPLINE", &[0.0, 2.0], &cubic),
    );
    add_track(
        &mut root,
        &mut bin,
        animation,
        Track {
            node: 0,
            property: "scale",
            interpolation: "STEP",
            times: &[0.0, 1.0],
            values: &[[1.0; 3], [2.0; 3]],
        },
    );
    let rotation = [
        [0.0; 4],
        [0.0, 0.0, 0.0, 1.0],
        [0.0, 0.0, 0.2, 0.0],
        [0.0, 0.0, 0.2, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0; 4],
    ];
    add_track(
        &mut root,
        &mut bin,
        animation,
        Track {
            node: 0,
            property: "rotation",
            interpolation: "CUBICSPLINE",
            times: &[0.0, 2.0],
            values: &rotation,
        },
    );
    let mut server = server_with(root, bin);
    let handle = server.load::<AnimationClip>(CLIP).unwrap();
    server.poll();
    let assets = server.assets::<AnimationClip>();
    let clip = assets.get(handle).unwrap();
    let track = &clip.tracks[&tip_path()];
    let translation = track.translation.as_ref().unwrap();
    assert_eq!(translation.interpolation, Interpolation::CubicSpline);
    assert_eq!(translation.times, [0.0, 2.0]);
    assert_eq!(translation.values, cubic.map(Vec3::from_array));
    let scale = track.scale.as_ref().unwrap();
    assert_eq!(scale.interpolation, Interpolation::Step);
    assert_eq!(scale.values, [Vec3::ONE, Vec3::splat(2.0)]);
    let quats = track.rotation.as_ref().unwrap();
    assert_eq!(quats.interpolation, Interpolation::CubicSpline);
    assert_eq!(quats.values, rotation.map(Quat::from_array));
}

#[test]
fn unnamed_and_named_clips_keep_the_order_of_the_file() {
    let (mut root, mut bin) = animation_fixture::clip_only();
    for name in [None, Some("Walk")] {
        let index = add_animation(&mut root, name);
        add_track(
            &mut root,
            &mut bin,
            index,
            translation_track(0, "LINEAR", &[0.0, 1.0], &[[0.0; 3], [1.0; 3]]),
        );
    }
    let mut server = server_with(root, bin);
    let model = server.load::<Model>(FILE).unwrap();
    let a = server.load::<AnimationClip>(CLIP).unwrap();
    let b = server
        .load::<AnimationClip>(&format!("{FILE}#Animation1"))
        .unwrap();
    server.poll();
    let models = server.assets::<Model>();
    let model = models.get(model).unwrap();
    let order: Vec<_> = model
        .clips
        .iter()
        .map(|(name, path)| (name.as_str(), path.to_string()))
        .collect();
    assert_eq!(
        order,
        [
            ("Animation0", CLIP.to_owned()),
            ("Walk", format!("{FILE}#Animation1"))
        ]
    );
    let clips = server.assets::<AnimationClip>();
    assert_eq!(clips.get(a).unwrap().name, "Animation0");
    assert_eq!(clips.get(b).unwrap().name, "Walk");
}

fn expect_error(times: &[f32], values: &[[f32; 3]], interpolation: &str, message: &str) {
    let (mut root, mut bin) = animation_fixture::clip_only();
    let animation = add_animation(&mut root, Some("Bad clip"));
    add_track(
        &mut root,
        &mut bin,
        animation,
        translation_track(0, interpolation, times, values),
    );
    let mut server = server_with(root, bin);
    let handle = server.load::<AnimationClip>(CLIP).unwrap();
    server.poll();
    assert!(
        matches!(
            server.handle_state(handle),
            Some(LoadState::Failed(AssetError::Parse { path, cause, .. }))
                if path == CLIP && cause.contains("Bad clip") && cause.contains(message)
        ),
        "{:?}",
        server.handle_state(handle)
    );
}

#[test]
fn malformed_animation_keys_report_the_file_and_animation() {
    for times in [[0.0, f32::NAN], [0.0, f32::INFINITY]] {
        expect_error(&times, &[[0.0; 3], [1.0; 3]], "LINEAR", "finite");
    }
    for times in [[1.0, 1.0], [2.0, 1.0]] {
        expect_error(&times, &[[0.0; 3], [1.0; 3]], "STEP", "increase");
    }
    expect_error(
        &[0.0, 1.0],
        &[[0.0; 3], [f32::NAN, 0.0, 0.0]],
        "LINEAR",
        "finite",
    );
    expect_error(&[0.0, 1.0], &[[0.0; 3]; 5], "CUBICSPLINE", "count");
    expect_error(&[0.0, 1.0], &[[0.0; 3]; 1], "LINEAR", "count");
}

#[test]
fn a_clip_from_a_second_file_has_the_same_target_as_the_spawned_bone() {
    let reader = MemoryReader::default();
    let (root, bin) = skin_fixture::skinned_mesh();
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let (mut root, mut bin) = animation_fixture::clip_only();
    let animation = add_animation(&mut root, Some("Bend"));
    add_track(
        &mut root,
        &mut bin,
        animation,
        translation_track(0, "LINEAR", &[0.0, 1.0], &[[0.0; 3], [1.0; 3]]),
    );
    reader.insert(MOVES, glb::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server.load::<Model>(FILE).unwrap();
    let clip_handle = server
        .load::<AnimationClip>(&format!("{MOVES}#Animation0"))
        .unwrap();
    server.poll();
    let clips = server.assets::<AnimationClip>();
    let clip = clips.get(clip_handle).unwrap();
    let mut world = World::new();
    world.insert_resource(server);
    let model: ModelInstanceNode =
        serde_json::from_value(json!({"model": FILE, "name": "Instance"})).unwrap();
    let first = spawn_model(&mut world, &model, None).unwrap();
    let second = spawn_model(&mut world, &model, None).unwrap();
    for animator in [first, second] {
        assert_eq!(
            world
                .get_component::<Animator>(animator)
                .unwrap()
                .model
                .to_string(),
            FILE
        );
        let targets: Vec<_> = world
            .query::<AnimationTarget>()
            .into_iter()
            .filter(|(_, target)| target.animator == animator)
            .collect();
        assert_eq!(targets.len(), 4);
        let (entity, target) = targets
            .iter()
            .find(|(id, _)| {
                world
                    .get_component::<Name>(*id)
                    .is_some_and(|name| name.0 == "Tip")
            })
            .unwrap();
        assert_eq!(target.path, tip_path());
        assert!(clip.tracks.contains_key(&target.path));
        assert_eq!(target.rest, Transform3D::from_xyz(0.0, 1.0, 0.0));
        assert_eq!(
            Some(&target.rest),
            world.get_component::<Transform3D>(*entity)
        );
    }
    assert_eq!(world.query::<Animator>().len(), 2);
}

#[test]
fn names_are_hashed_with_unambiguous_boundaries() {
    assert_ne!(
        BonePathId::from_names(["a", "bc"]),
        BonePathId::from_names(["ab", "c"])
    );
    assert_ne!(
        BonePathId::from_names(["a/b"]),
        BonePathId::from_names(["a", "b"])
    );
    assert_ne!(
        BonePathId::from_names(["a", "b"]),
        BonePathId::from_names(["b", "a"])
    );
}

#[test]
fn one_clip_binds_the_name_paths_of_each_explicit_scene() {
    let (mut root, mut bin) = animation_fixture::clip_only();
    root["scenes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"nodes": [2]}));
    let animation = add_animation(&mut root, Some("Bend"));
    add_track(
        &mut root,
        &mut bin,
        animation,
        translation_track(0, "LINEAR", &[0.0, 1.0], &[[0.0; 3], [1.0; 3]]),
    );
    let mut server = server_with(root, bin);
    let alternate = format!("{FILE}#Scene1");
    let model = server.load::<Model>(&alternate).unwrap();
    let clip_handle = server.load::<AnimationClip>(CLIP).unwrap();
    server.poll();
    let models = server.assets::<Model>();
    let alternate_model = models.get(model).unwrap();
    assert_eq!(alternate_model.clips[0].1.to_string(), CLIP);
    let clips = server.assets::<AnimationClip>();
    let clip = clips.get(clip_handle).unwrap();
    let other_path = BonePathId::from_names(["Root", "Tip"]);
    assert_eq!(clip.tracks.len(), 2);
    assert!(clip.tracks.contains_key(&tip_path()));
    assert_eq!(clip.tracks[&other_path].path, "Root/Tip");
    assert_eq!(
        clip.tracks[&other_path].translation,
        clip.tracks[&tip_path()].translation
    );

    let mut world = World::new();
    world.insert_resource(server);
    let instance: ModelInstanceNode = serde_json::from_value(json!({"model": alternate})).unwrap();
    let animator = spawn_model(&mut world, &instance, None).unwrap();
    assert!(world.get_component::<Animator>(animator).is_some());
    let targets = world.query::<AnimationTarget>();
    assert_eq!(targets.len(), 2);
    assert!(targets
        .iter()
        .any(|(_, target)| target.path == other_path && target.animator == animator));
}

#[test]
fn a_morph_weight_channel_does_not_supply_a_transform_track() {
    let (mut root, mut bin) = skin_fixture::skinned_mesh();
    root["meshes"][0]["primitives"][0]["targets"] = json!([{"POSITION": 0}]);
    let animation = add_animation(&mut root, Some("Mixed"));
    add_track(
        &mut root,
        &mut bin,
        animation,
        Track {
            node: 0,
            property: "weights",
            interpolation: "LINEAR",
            times: &[0.0, 2.0],
            values: &[[0.0], [1.0]],
        },
    );
    add_track(
        &mut root,
        &mut bin,
        animation,
        translation_track(1, "LINEAR", &[0.0, 1.0], &[[0.0; 3], [1.0; 3]]),
    );
    let mut server = server_with(root, bin);
    let handle = server.load::<AnimationClip>(CLIP).unwrap();
    server.poll();
    let assets = server.assets::<AnimationClip>();
    let clip = assets.get(handle).unwrap();
    assert_eq!(clip.tracks.len(), 1);
    assert!(clip.tracks.contains_key(&tip_path()));
    assert_eq!(clip.length, 1.0);
}

#[test]
fn a_clip_only_file_without_scenes_keeps_the_root_name_path() {
    let (mut root, mut bin) = animation_fixture::clip_only();
    root.as_object_mut().unwrap().remove("scene");
    root.as_object_mut().unwrap().remove("scenes");
    let animation = add_animation(&mut root, Some("Bend"));
    add_track(
        &mut root,
        &mut bin,
        animation,
        translation_track(0, "LINEAR", &[0.0, 1.0], &[[0.0; 3], [1.0; 3]]),
    );
    let mut server = server_with(root, bin);
    let model = server.load::<Model>(FILE).unwrap();
    let handle = server.load::<AnimationClip>(CLIP).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let clips = server.assets::<AnimationClip>();
    assert_eq!(
        clips.get(handle).unwrap().tracks[&tip_path()].path,
        "Armature/Root/Tip"
    );
    let models = server.assets::<Model>();
    assert_eq!(models.get(model).unwrap().clips[0].1.to_string(), CLIP);
}

#[test]
fn invalid_rotation_key_values_do_not_load() {
    for invalid_rotation in [[0.0; 4], [0.0, 0.0, 0.0, 2.0]] {
        let (mut root, mut bin) = animation_fixture::clip_only();
        let animation = add_animation(&mut root, Some("Broken rotation"));
        add_track(
            &mut root,
            &mut bin,
            animation,
            Track {
                node: 0,
                property: "rotation",
                interpolation: "LINEAR",
                times: &[0.0, 1.0],
                values: &[[0.0, 0.0, 0.0, 1.0], invalid_rotation],
            },
        );
        let mut server = server_with(root, bin);
        let handle = server.load::<AnimationClip>(CLIP).unwrap();
        server.poll();
        assert!(
            matches!(server.handle_state(handle),
                Some(LoadState::Failed(AssetError::Parse { path, cause, .. }))
                if path == CLIP && cause.contains("Broken rotation") && cause.contains("unit quaternion")
            ),
            "{:?}",
            server.handle_state(handle)
        );
    }
}

#[test]
fn normalized_integer_rotation_keys_keep_their_quantized_values() {
    let (mut root, mut bin) = animation_fixture::clip_only();
    let animation = add_animation(&mut root, Some("Turn"));
    add_track(
        &mut root,
        &mut bin,
        animation,
        Track {
            node: 0,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0]],
        },
    );
    let output = root["animations"][0]["samplers"][0]["output"]
        .as_u64()
        .unwrap() as usize;
    let view = root["accessors"][output]["bufferView"].as_u64().unwrap() as usize;
    let offset = root["bufferViews"][view]["byteOffset"].as_u64().unwrap() as usize;
    root["accessors"][output]["componentType"] = json!(5120);
    root["accessors"][output]["normalized"] = json!(true);
    root["bufferViews"][view]["byteLength"] = json!(8);
    bin[offset..offset + 8].copy_from_slice(&[0, 0, 0, 127, 0, 0, 90, 90]);
    let mut server = server_with(root, bin);
    let handle = server.load::<AnimationClip>(CLIP).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let clips = server.assets::<AnimationClip>();
    let keys = clips.get(handle).unwrap().tracks[&tip_path()]
        .rotation
        .as_ref()
        .unwrap();
    assert_eq!(keys.values[0], Quat::IDENTITY);
    assert!(keys.values[1].abs_diff_eq(
        Quat::from_xyzw(0.0, 0.0, 90.0 / 127.0, 90.0 / 127.0),
        0.00001
    ));
}

#[test]
fn a_channel_cannot_bind_an_ambiguous_name_path_in_its_scene() {
    let (mut root, mut bin) = animation_fixture::clip_only();
    root["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "Tip"}));
    root["nodes"][2]["children"]
        .as_array_mut()
        .unwrap()
        .push(json!(3));
    let animation = add_animation(&mut root, Some("Bend"));
    add_track(
        &mut root,
        &mut bin,
        animation,
        translation_track(0, "LINEAR", &[0.0, 1.0], &[[0.0; 3], [1.0; 3]]),
    );
    let mut server = server_with(root, bin);
    let handle = server.load::<AnimationClip>(CLIP).unwrap();
    server.poll();
    assert!(
        matches!(
            server.handle_state(handle),
            Some(LoadState::Failed(AssetError::Parse { path, cause, .. }))
                if path == CLIP && cause.contains("Bend") && cause.contains("ambiguous name path Armature/Root/Tip")
        ),
        "{:?}",
        server.handle_state(handle)
    );
}

#[test]
fn cubic_spline_requires_two_keyframes() {
    expect_error(&[0.0], &[[0.0; 3]; 3], "CUBICSPLINE", "two keyframes");
}
