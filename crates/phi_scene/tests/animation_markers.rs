#[path = "gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "gltf_fixture/glb.rs"]
mod glb;
#[path = "gltf_fixture/skinned_mesh.rs"]
mod skinned_mesh;
#[path = "gltf_fixture/animation.rs"]
mod tracks;

use std::collections::BTreeMap;

use phi_asset::{AssetServer, LoadState, MemoryReader, ProjectPath};
use phi_core::{Entity, World};
use phi_scene::{
    descendants, export_scene, load_scene_into_world, parse_prefab_json, spawn_model, spawn_prefab,
    AnimatorMarkers, GltfLoader, MarkerEvent, MarkerEvents, MarkerFile, Model, ModelInstanceNode,
    ModelPath, PrefabDocument, PrefabInstanceNode, PrefabLibrary, SceneDocument,
};
use serde_json::{json, Value};

const HARROW: &str = "assets/models/characters/harrow.glb";
const MOVES: &str = "assets/models/characters/harrow-moves.glb";
const PREFAB: &str = "prefabs/harrow.pfb";
const CRATE: &str = "assets/models/crate.glb";
const SKINNED: &str = "assets/models/characters/skinned.glb";

/// A clip-only file with one clip for each name and length.
fn clips(clips: &[(&str, f32)]) -> Vec<u8> {
    let (mut root, mut bytes) = clip_only::clip_only();
    for &(name, length) in clips {
        let clip = tracks::add_animation(&mut root, Some(name));
        tracks::add_track(
            &mut root,
            &mut bytes,
            clip,
            tracks::Track {
                node: 0,
                property: "translation",
                interpolation: "LINEAR",
                times: &[0.0, length],
                values: &[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            },
        );
    }
    glb::glb(root, bytes)
}

fn world() -> World {
    world_with(&[HARROW, MOVES, CRATE, SKINNED])
}

/// A world with all the files in its reader, and `ready` loaded.
fn world_with(ready: &[&str]) -> World {
    let reader = MemoryReader::default();
    reader
        .insert(HARROW, clips(&[("Right_Hook", 0.87), ("Walk", 1.0)]))
        .unwrap();
    reader.insert(MOVES, clips(&[("Crusher", 1.2)])).unwrap();
    reader.insert(CRATE, clips(&[])).unwrap();
    let (root, bytes) = skinned_mesh::skinned_mesh();
    reader.insert(SKINNED, glb::glb(root, bytes)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    for &file in ready {
        let handle = server.load::<Model>(file).unwrap();
        server.poll();
        assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    }
    let mut world = World::new();
    world.insert_resource(server);
    world
}

fn harrow_prefab(animator: &Value) -> Value {
    json!({
        "version": 23,
        "root": {
            "name": "Harrow",
            "children": [{ "name": "Body", "model": HARROW, "animator": animator }]
        }
    })
}

fn try_spawn(world: &mut World, prefab: Value) -> Result<Entity, phi_scene::SceneError> {
    let prefab: PrefabDocument = serde_json::from_value(prefab).unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    spawn_prefab(world, &library, &instance, None)
}

fn spawn(world: &mut World, prefab: Value) -> Entity {
    try_spawn(world, prefab).unwrap()
}

/// The error of a prefab whose model placement has this animator field.
fn prefab_error(animator: &Value) -> String {
    let mut world = world();
    let error = try_spawn(&mut world, harrow_prefab(animator)).unwrap_err();
    assert!(world.entities().is_empty(), "the prefab spawned nothing");
    error.to_string()
}

/// The error of a scene with one model placement and this animator field. The scene before it
/// stays.
fn scene_error(model: &str, animator: &Value) -> String {
    let mut world = world();
    let before = world.spawn();
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 23,
        "entities": [{ "model": model, "animator": animator }]
    }))
    .unwrap();
    let error = load_scene_into_world(&mut world, &scene).unwrap_err();
    assert_eq!(world.entities(), [before]);
    error.to_string()
}

fn model_root(world: &World, root: Entity) -> Entity {
    descendants(world, root)
        .into_iter()
        .find(|&entity| world.get_component::<AnimatorMarkers>(entity).is_some())
        .expect("the model root has markers")
}

fn times(markers: &AnimatorMarkers, file: &str, clip: &str) -> Vec<(f32, String)> {
    markers
        .clip(&ModelPath::new(file).unwrap(), clip)
        .map(|clip| {
            clip.iter()
                .map(|marker| (marker.time, marker.name.to_string()))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_prefab_with_markers_gives_the_model_root_its_markers_and_their_source() {
    let mut world = world();
    let root = spawn(
        &mut world,
        harrow_prefab(&json!({
            "markers": {
                "Right_Hook": { "recover": 0.87, "lunge": 0.2, "contact": 0.4 },
                "Walk": { "step": [0.5, 0.0] }
            },
            "clip_files": { MOVES: { "Crusher": { "contact": 0.5033 } } }
        })),
    );
    let body = model_root(&world, root);
    let markers = world.get_component::<AnimatorMarkers>(body).unwrap();
    let named = |pairs: &[(f32, &str)]| -> Vec<(f32, String)> {
        pairs
            .iter()
            .map(|&(time, name)| (time, name.to_owned()))
            .collect()
    };
    assert_eq!(
        times(markers, HARROW, "Right_Hook"),
        named(&[(0.2, "lunge"), (0.4, "contact"), (0.87, "recover")])
    );
    assert_eq!(
        times(markers, HARROW, "Walk"),
        named(&[(0.0, "step"), (0.5, "step")])
    );
    assert_eq!(
        times(markers, MOVES, "Crusher"),
        named(&[(0.5033, "contact")])
    );
    let source = markers.source().unwrap();
    assert_eq!(
        source.file,
        MarkerFile::Prefab(ProjectPath::new(PREFAB).unwrap())
    );
    assert_eq!(source.node, "root.children[0]");
}

#[test]
fn an_animator_field_below_version_23_is_a_version_error() {
    let scene = serde_json::from_value::<SceneDocument>(json!({
        "version": 22,
        "entities": [{ "name": "Arena", "children": [{ "model": HARROW, "animator": {} }] }]
    }))
    .unwrap_err();
    assert_eq!(
        scene.to_string(),
        "entities[0].children[0].animator: animator needs scene version 23"
    );
    let mut prefab = harrow_prefab(&json!({}));
    prefab["version"] = json!(22);
    let prefab = serde_json::from_value::<PrefabDocument>(prefab).unwrap_err();
    assert_eq!(
        prefab.to_string(),
        "root.children[0].animator: animator needs prefab version 23"
    );
}

#[test]
fn an_unknown_clip_gives_the_prefab_the_json_path_and_the_clips_of_the_file() {
    assert_eq!(
        prefab_error(&json!({ "markers": { "Right_Hok": { "contact": 0.4 } } })),
        format!(
            "prefab {PREFAB}: root.children[0].animator.markers.Right_Hok: {HARROW} has no clip \
             Right_Hok. It has Right_Hook, Walk."
        )
    );
    assert_eq!(
        scene_error(
            HARROW,
            &json!({ "clip_files": { MOVES: { "Crush": { "contact": 0.4 } } } })
        ),
        format!(
            "entities[0].animator.clip_files[\"{MOVES}\"].Crush: {MOVES} has no clip Crush. It \
             has Crusher."
        )
    );
}

#[test]
fn a_time_out_of_the_clip_gives_the_range_of_the_clip() {
    assert_eq!(
        prefab_error(&json!({ "markers": { "Right_Hook": { "recover": 0.95 } } })),
        format!(
            "prefab {PREFAB}: root.children[0].animator.markers.Right_Hook.recover: needs a time \
             from 0 to 0.87 seconds, such as 0.44. It is 0.95."
        )
    );
    assert_eq!(
        scene_error(
            HARROW,
            &json!({ "markers": { "Walk": { "step": [0.5, -0.1] } } })
        ),
        "entities[0].animator.markers.Walk.step[1]: needs a time from 0 to 1 seconds, such as \
         0.5. It is -0.1."
    );
}

#[test]
fn a_time_that_is_not_finite_gives_its_index() {
    assert_eq!(
        scene_error(
            HARROW,
            &json!({ "markers": { "Walk": { "step": [0.5, 1e39] } } })
        ),
        "entities[0].animator.markers.Walk.step[1]: needs a finite time in seconds, such as 0.5. \
         It is inf."
    );
}

#[test]
fn one_marker_with_the_same_time_two_times_is_an_error() {
    assert_eq!(
        scene_error(
            HARROW,
            &json!({ "markers": { "Walk": { "step": [0.1, 0.5, 0.1] } } })
        ),
        "entities[0].animator.markers.Walk.step: has the time 0.1 two times."
    );
}

#[test]
fn a_marker_needs_a_name() {
    assert_eq!(
        scene_error(HARROW, &json!({ "markers": { "Walk": { "": 0.1 } } })),
        "entities[0].animator.markers.Walk: a marker needs a name, such as contact."
    );
}

#[test]
fn the_placed_model_is_not_a_clip_file() {
    assert_eq!(
        scene_error(
            HARROW,
            &json!({ "clip_files": { HARROW: { "Walk": { "step": 0.1 } } } })
        ),
        format!(
            "entities[0].animator.clip_files[\"{HARROW}\"]: put the clips of the placed model in \
             animator.markers."
        )
    );
}

#[test]
fn a_model_with_no_clips_has_no_animator_field() {
    assert_eq!(
        scene_error(CRATE, &json!({})),
        format!("entities[0].animator: {CRATE} has no clips, so it has no animator.")
    );
}

#[test]
fn scenes_and_prefabs_wait_for_each_clip_file() {
    let animator = json!({ "clip_files": { MOVES: { "Crusher": { "contact": 0.5 } } } });
    let moves = ModelPath::new(MOVES).unwrap().asset_path().clone();
    let prefab: PrefabDocument = serde_json::from_value(harrow_prefab(&animator)).unwrap();
    assert!(prefab.asset_paths().contains(&moves));
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 23,
        "entities": [{ "model": HARROW, "animator": animator }]
    }))
    .unwrap();
    let paths = scene
        .asset_paths(
            &PrefabLibrary::default(),
            &phi_scene::CollisionLayerNames::default(),
        )
        .unwrap();
    assert!(paths.contains(&moves));
    let mut world = world_with(&[HARROW]);
    let error = load_scene_into_world(&mut world, &scene).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("cannot prepare scene assets: asset {MOVES} is not ready")
    );
}

/// The scene as its file text gives it, so that each `f32` keeps its short form.
fn exported(world: &World) -> Value {
    let text = serde_json::to_string(&export_scene(world).unwrap()).unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
fn scene_export_keeps_the_markers_of_each_model_placement() {
    let mut world = world();
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 23,
        "entities": [
            {
                "name": "Body",
                "model": HARROW,
                "animator": {
                    "markers": {
                        "Walk": { "step": [0.5, 0.0], "run": [] },
                        "Right_Hook": { "contact": 0.4 }
                    },
                    "clip_files": { MOVES: { "Crusher": { "contact": 0.5033 } } }
                }
            },
            { "name": "Idle", "model": HARROW, "animator": { "markers": { "Walk": {} } } },
            { "name": "Plain", "model": HARROW }
        ]
    }))
    .unwrap();
    let roots = load_scene_into_world(&mut world, &scene).unwrap();
    let markers = world.get_component::<AnimatorMarkers>(roots[0]).unwrap();
    let source = markers.source().unwrap();
    assert_eq!(source.file, MarkerFile::Scene);
    assert_eq!(source.node, "entities[0]");

    let first = exported(&world);
    assert_eq!(
        first["entities"][0]["animator"],
        json!({
            "markers": {
                "Right_Hook": { "contact": 0.4 },
                "Walk": { "step": [0.0, 0.5] }
            },
            "clip_files": { MOVES: { "Crusher": { "contact": 0.5033 } } }
        })
    );
    assert_eq!(first["entities"][1].get("animator"), None);
    assert_eq!(first["entities"][2].get("animator"), None);
    let again: SceneDocument = serde_json::from_value(first.clone()).unwrap();
    load_scene_into_world(&mut world, &again).unwrap();
    assert_eq!(exported(&world), first);
}

#[test]
fn a_name_two_times_in_the_animator_field_of_a_prefab_is_an_error_with_its_path() {
    let error = |animator: &str| {
        let error = parse_prefab_json(
            format!(
                r#"{{ "version": 23, "root": {{ "model": "{HARROW}", "animator": {animator} }} }}"#
            )
            .as_bytes(),
        )
        .unwrap_err()
        .to_string();
        // A file error also gives its line and column.
        error.split(" at line ").next().unwrap().to_owned()
    };
    assert_eq!(
        error(r#"{ "markers": { "Walk": { "step": 0.1, "step": 0.5 } } }"#),
        "root.animator.markers.Walk.step: the object has the key \"step\" two times"
    );
    assert_eq!(
        error(r#"{ "markers": { "Walk": {}, "Walk": {} } }"#),
        "root.animator.markers.Walk: the object has the key \"Walk\" two times"
    );
    assert_eq!(
        error(&format!(
            r#"{{ "clip_files": {{ "{MOVES}": {{}}, "{MOVES}": {{}} }} }}"#
        )),
        format!(
            "root.animator.clip_files[\"{MOVES}\"]: the object has the key \"{MOVES}\" two times"
        )
    );
    assert_eq!(
        error(&format!(
            r#"{{ "clip_files": {{ "{MOVES}": {{ "Crusher": {{ "hit": 0.1, "hit": 0.2 }} }} }} }}"#
        )),
        format!("root.animator.clip_files[\"{MOVES}\"].Crusher.hit: the object has the key \"hit\" two times")
    );
}

#[test]
fn a_bad_marker_in_a_prefab_of_a_scene_gives_the_prefab_file_and_keeps_the_old_scene() {
    let mut world = world();
    let prefab: PrefabDocument = serde_json::from_value(harrow_prefab(
        &json!({ "markers": { "Walk": { "step": 2.0 } } }),
    ))
    .unwrap();
    world.insert_resource(
        PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap(),
    );
    let before = world.spawn();
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 23,
        "entities": [{ "prefab": PREFAB }]
    }))
    .unwrap();
    let error = load_scene_into_world(&mut world, &scene).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "prefab {PREFAB}: root.children[0].animator.markers.Walk.step: needs a time from 0 \
             to 1 seconds, such as 0.5. It is 2."
        )
    );
    assert_eq!(world.entities(), [before]);
}

#[test]
fn a_skinned_model_with_no_clips_gives_markers_to_the_clips_of_other_files() {
    let mut world = world();
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 23,
        "entities": [{
            "model": SKINNED,
            "animator": { "clip_files": { MOVES: { "Crusher": { "contact": 0.5 } } } }
        }]
    }))
    .unwrap();
    let roots = load_scene_into_world(&mut world, &scene).unwrap();
    let markers = world.get_component::<AnimatorMarkers>(roots[0]).unwrap();
    assert_eq!(
        times(markers, MOVES, "Crusher"),
        [(0.5, "contact".to_owned())]
    );
}

#[test]
fn a_model_with_no_clips_in_a_prefab_gives_the_prefab_file() {
    let mut world = world();
    let mut prefab = harrow_prefab(&json!({ "markers": { "Walk": { "step": 0.1 } } }));
    prefab["root"]["children"][0]["model"] = json!(CRATE);
    let error = try_spawn(&mut world, prefab).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "prefab {PREFAB}: root.children[0].animator: {CRATE} has no clips, so it has no \
             animator."
        )
    );
}

#[test]
fn spawn_model_checks_the_markers_of_the_model() {
    let mut world = world();
    let instance: ModelInstanceNode = serde_json::from_value(json!({
        "model": HARROW,
        "animator": { "markers": { "Walk": { "step": -1.0 } } }
    }))
    .unwrap();
    let error = spawn_model(&mut world, &instance, None).unwrap_err();
    assert_eq!(
        error.to_string(),
        "model.animator.markers.Walk.step: needs a time from 0 to 1 seconds, such as 0.5. It is \
         -1."
    );
    assert!(world.entities().is_empty());
}

#[test]
fn a_scene_load_clears_the_marker_events() {
    let mut world = world();
    let old = world.spawn();
    world.insert_resource(MarkerEvents(vec![MarkerEvent {
        entity: old,
        layer: None,
        clip: "Walk".to_owned(),
        file: ModelPath::new(HARROW).unwrap(),
        name: "step".into(),
        time: 0.1,
        weight: 1.0,
    }]));
    let scene: SceneDocument = serde_json::from_value(json!({ "version": 23 })).unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    assert_eq!(world.get_resource::<MarkerEvents>(), None);
}

#[test]
fn the_prefab_export_keeps_the_key_order_of_the_file() {
    // The keys are not in sorted order, so a sorted map would write another text.
    let text = format!(
        r#"{{"version":{version},"root":{{"name":"Harrow","children":[{{"name":"Body","model":"{HARROW}","animator":{{"markers":{{"Walk":{{"step":0.5}}}}}},"hidden":true}}],"tag":"enemy"}}}}"#,
        version = phi_scene::SCENE_VERSION
    );
    let mut world = world();
    let prefab: Value = serde_json::from_str(&text).unwrap();
    let harrow = try_spawn(&mut world, prefab).unwrap();
    let path = ProjectPath::new(PREFAB).unwrap();
    let exported =
        phi_scene::export_instance_markers(&world, &path, harrow, text.as_bytes()).unwrap();
    assert_eq!(serde_json::to_string(&exported).unwrap(), text);
}
