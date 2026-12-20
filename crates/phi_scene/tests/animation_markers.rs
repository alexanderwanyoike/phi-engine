#[path = "gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "gltf_fixture/glb.rs"]
mod glb;
#[path = "gltf_fixture/animation.rs"]
mod tracks;

use std::collections::BTreeMap;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, World};
use phi_scene::{
    descendants, spawn_prefab, AnimatorMarkers, GltfLoader, MarkerFile, Model, ModelPath,
    PrefabDocument, PrefabInstanceNode, PrefabLibrary,
};
use serde_json::{json, Value};

const HARROW: &str = "assets/models/characters/harrow.glb";
const MOVES: &str = "assets/models/characters/harrow-moves.glb";
const PREFAB: &str = "prefabs/harrow.pfb";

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
    let reader = MemoryReader::default();
    reader
        .insert(HARROW, clips(&[("Right_Hook", 0.87), ("Walk", 1.0)]))
        .unwrap();
    reader.insert(MOVES, clips(&[("Crusher", 1.2)])).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    for file in [HARROW, MOVES] {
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

fn spawn(world: &mut World, prefab: Value) -> Entity {
    let prefab: PrefabDocument = serde_json::from_value(prefab).unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    spawn_prefab(world, &library, &instance, None).unwrap()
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
    assert_eq!(source.file, MarkerFile::Prefab(PREFAB.to_owned()));
    assert_eq!(source.node, "root.children[0]");
}
