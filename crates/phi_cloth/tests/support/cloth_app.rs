//! An app with the physics, the clips and the cloth in the order of a project, and the test
//! model of the cloth design with its two tails.

// Each test binary uses only a part of these helpers.
#![allow(dead_code)]

use phi_animation::AnimationPlugin;
use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_cloth::ClothPlugin;
use phi_core::{App, Entity, Name, Vec3, World};
use phi_physics::{Physics3DPlugin, PhysicsSettings};
use phi_scene::{
    apply_scene_command, load_scene_into_world, world_transform_3d, ClothBody, CollisionLayerNames,
    GltfLoader, Model, RigCloth, SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

use super::cloth_character::{cloth_character, tail_bones, TAIL_COLUMNS, TAIL_ROWS};

pub const DT: f32 = 1.0 / 60.0;
pub const MODEL: &str = "assets/models/cloth.glb";
pub const PINNED_ROWS: usize = 3;

pub fn rig() -> Value {
    let tail = |name: &str, tail: char| {
        json!({
            "name": name,
            "bones": tail_bones(tail, TAIL_ROWS),
            "columns": TAIL_COLUMNS,
            "pinned_rows": PINNED_ROWS,
        })
    };
    json!({ "layers": ["cloth"], "mask": ["world"], "cloth": [tail("tail_a", 'A'), tail("tail_b", 'B')] })
}

pub fn body() -> Value {
    json!({ "name": "Body", "model": MODEL, "physics_rig": rig() })
}

/// The app with the model at the root of the scene, and the clip `clip` that loops on it.
/// `after` adds systems after the cloth plugin.
pub fn app(clip: &str, after: impl FnOnce(&mut App)) -> App {
    app_with(clip, |_| {}, after)
}

/// The same app, and `between` adds systems between the clips and the cloth plugin.
pub fn app_with(clip: &str, between: impl FnOnce(&mut App), after: impl FnOnce(&mut App)) -> App {
    app_of(body(), clip, between, after)
}

/// The same app with the model node `body`.
pub fn app_of(
    body: Value,
    clip: &str,
    between: impl FnOnce(&mut App),
    after: impl FnOnce(&mut App),
) -> App {
    let mut app = app_with_no_clip(body, between, after);
    play(&mut app.world, clip);
    app
}

/// The same app with the model node `body`, which plays no clip.
pub fn app_with_no_clip(
    body: Value,
    between: impl FnOnce(&mut App),
    after: impl FnOnce(&mut App),
) -> App {
    app_of_scene(vec![body], between, after)
}

/// The same app with the scene `entities`, which has the model `Body` in it and plays no clip.
pub fn app_of_scene(
    entities: Vec<Value>,
    between: impl FnOnce(&mut App),
    after: impl FnOnce(&mut App),
) -> App {
    let mut app = App::new();
    app.insert_resource(PhysicsSettings {
        layers: CollisionLayerNames::new(vec!["world".into(), "cloth".into(), "parts".into()])
            .unwrap(),
        ..PhysicsSettings::default()
    });
    app.add_plugin(Physics3DPlugin).add_plugin(AnimationPlugin);
    between(&mut app);
    app.add_plugin(ClothPlugin);
    after(&mut app);
    let reader = MemoryReader::default();
    reader.insert(MODEL, cloth_character(TAIL_ROWS)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    app.world.insert_resource(server);
    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": 25, "entities": entities })).unwrap();
    load_scene_into_world(&mut app.world, &scene).unwrap();
    app
}

pub fn play(world: &mut World, clip: &str) {
    let id = named(world, "Body").to_u64();
    let command = json!({ "type": "play_animation", "id": id, "clip": clip, "loop": true });
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command).unwrap();
}

pub fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .map(|(entity, _)| entity)
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
}

/// The particles of each piece of `Body` after the last step.
pub fn particles(world: &World) -> Vec<Vec<Vec3>> {
    let body = world.get_component::<ClothBody>(named(world, "Body"));
    let body = body.expect("the model has its cloth entries");
    body.pieces
        .iter()
        .map(|piece| piece.positions.clone())
        .collect()
}

/// The world positions of the bones of each piece of `model`.
pub fn bone_places(world: &World, model: Entity) -> Vec<Vec<Vec3>> {
    let cloth = world.get_component::<RigCloth>(model).unwrap();
    cloth
        .pieces
        .iter()
        .map(|piece| {
            piece
                .bones
                .iter()
                .map(|&bone| Vec3::from(world_transform_3d(world, bone).unwrap().0.translation))
                .collect()
        })
        .collect()
}

/// Each free bone of each piece of `Body`, with its particle after the last step.
pub fn free_bones(world: &World) -> Vec<(Entity, Vec3)> {
    let model = named(world, "Body");
    let cloth = world.get_component::<RigCloth>(model).unwrap();
    let body = world.get_component::<ClothBody>(model).unwrap();
    cloth
        .pieces
        .iter()
        .zip(&body.pieces)
        .flat_map(|(piece, entry)| {
            let free = piece.pinned_bones()..piece.bones.len();
            free.map(|index| (piece.bones[index], entry.positions[index]))
        })
        .collect()
}
