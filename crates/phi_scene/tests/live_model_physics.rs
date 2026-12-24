//! A scene file has no place for the physics of a model, so the commands refuse it.

#[path = "gltf_fixture/clip_name_model.rs"]
mod clip_name_model;
#[path = "gltf_fixture/glb.rs"]
mod glb;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, Name, World};
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, Body, Collider3D, GltfLoader, Model,
    PhysicsFields, SceneCommand, SceneDocument, SceneError,
};
use serde_json::json;

const MODEL: &str = "assets/models/actor.glb";

/// A model with the bone Tip, and an entity on this bone.
fn world_with_a_model() -> World {
    let (root, bytes) = clip_name_model::model_with_clip_names(&[Some("Move")]);
    let reader = MemoryReader::default();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 17,
        "entities": [
            { "model": MODEL, "name": "Actor" },
            { "name": "Mount", "bone_attachment": { "model": "Actor", "bone": "Tip" } }
        ]
    }))
    .unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    world
}

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found.unwrap().0
}

fn set_body(world: &mut World, id: u64, body: Option<Body>) -> Result<(), SceneError> {
    apply_scene_command(world, SceneCommand::SetBody { id, body }).map(drop)
}

fn add_collider(world: &mut World, id: u64) -> Result<(), SceneError> {
    let collider = Some(Collider3D::default());
    apply_scene_command(world, SceneCommand::SetCollider3D { id, collider }).map(drop)
}

#[test]
fn an_entity_of_a_model_file_takes_no_physics() {
    let mut world = world_with_a_model();
    for name in ["Actor", "Tip"] {
        let entity = named(&world, name);
        let id = entity.to_u64();
        let reason = "the scene file cannot keep the physics of a model. Use an entity above the \
                      model or an entity on one of its bones";
        let error = set_body(&mut world, id, Some(Body::default())).unwrap_err();
        assert_eq!(error.to_string(), format!("entity {id}.body: {reason}"));
        let error = add_collider(&mut world, id).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("entity {id}.collider3d: {reason}")
        );
        assert!(world.get_component::<Body>(entity).is_none());
        assert!(world.get_component::<Collider3D>(entity).is_none());
        set_body(&mut world, id, None).unwrap();
    }
}

#[test]
fn an_entity_on_a_bone_takes_a_collider_and_no_body() {
    let mut world = world_with_a_model();
    let mount = named(&world, "Mount");
    let id = mount.to_u64();
    let error = set_body(&mut world, id, Some(Body::default())).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("entity {id}.body: a bone attachment cannot have a physics body")
    );
    assert!(world.get_component::<Body>(mount).is_none());

    add_collider(&mut world, id).unwrap();
    let scene = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert!(scene["entities"][1]["collider3d"].is_object(), "{scene}");
}

#[test]
fn a_command_removes_the_physics_that_a_script_gave_to_a_model() {
    let mut world = world_with_a_model();
    let actor = named(&world, "Actor");
    let id = actor.to_u64();
    let fields = Box::new(PhysicsFields {
        body: Some(Body::default()),
        collider3d: Some(Box::default()),
        ..PhysicsFields::default()
    });
    apply_scene_command(&mut world, SceneCommand::SetPhysics { id, fields }).unwrap();

    set_body(&mut world, id, None).unwrap();
    assert!(world.get_component::<Body>(actor).is_none());
    let collider = None;
    apply_scene_command(&mut world, SceneCommand::SetCollider3D { id, collider }).unwrap();
    assert!(world.get_component::<Collider3D>(actor).is_none());
}
