//! `StartRagdoll` makes each part of a rig dynamic and keeps the clip pose of its bone apart.

#[path = "gltf_fixture/animation.rs"]
mod animation;
#[path = "gltf_fixture/glb.rs"]
mod glb;
#[path = "gltf_fixture/rig.rs"]
mod rig;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, Name, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, Body, BodyKind, ClipPose,
    CollisionLayerNames, GltfLoader, Model, RagdollsEnabled, RigPart, SceneCommand,
    SceneCommandResult, SceneDocument,
};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/rig.glb";
const PARTS: [&str; 3] = ["Hips", "Chest", "LeftArm"];
/// Bones between and below the parts, which keep their clip.
const ANIMATED: [&str; 3] = ["Spine", "LeftForeArm", "LeftUpLeg"];

fn world(ragdolls: bool) -> World {
    let reader = MemoryReader::default();
    let (root, bytes) = rig::rig();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(CollisionLayerNames::new(vec!["parts".into(), "world".into()]).unwrap());
    if ragdolls {
        world.insert_resource(RagdollsEnabled);
    }
    world
}

fn part(bone: &str, joint: Option<Value>) -> Value {
    let mut part = json!({ "bone": bone, "shape": { "sphere": { "radius": 0.1 } }, "mass": 2 });
    if let Some(joint) = joint {
        part["joint"] = joint;
    }
    part
}

fn rig_of(parts: Vec<Value>) -> Value {
    json!({ "layers": ["parts"], "mask": ["world"], "parts": parts })
}

/// Hips has no joint, Chest a ball and LeftArm a hinge. Spine between Hips and Chest has no part.
fn full_rig() -> Value {
    rig_of(vec![
        part("Hips", None),
        part(
            "Chest",
            Some(json!({ "kind": "ball", "swing_degrees": 40 })),
        ),
        part(
            "LeftArm",
            Some(json!({ "kind": "hinge", "axis": [0, 0, 1], "limits_degrees": [-90, 10] })),
        ),
    ])
}

fn load(world: &mut World, rig: Option<Value>) -> Entity {
    let mut model = json!({ "name": "Body", "model": MODEL });
    if let Some(rig) = rig {
        model["physics_rig"] = rig;
    }
    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": 24, "entities": [model] })).unwrap();
    load_scene_into_world(world, &scene).unwrap();
    named(world, "Body")
}

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

/// The command as RPC and the scripts give it.
fn start(world: &mut World, model: Entity) -> Result<(), String> {
    let id = model.to_u64();
    let command: SceneCommand =
        serde_json::from_value(json!({ "type": "start_ragdoll", "id": id })).unwrap();
    match apply_scene_command(world, command) {
        Ok(SceneCommandResult::Updated { id: updated }) if updated == id => Ok(()),
        Ok(other) => panic!("{other:?}"),
        Err(error) => Err(error.to_string()),
    }
}

fn transform(world: &World, name: &str) -> Transform3D {
    *world
        .get_component::<Transform3D>(named(world, name))
        .unwrap()
}

fn kind(world: &World, name: &str) -> Option<BodyKind> {
    world
        .get_component::<Body>(named(world, name))
        .map(|body| body.kind)
}

fn clip_pose(world: &World, name: &str) -> Option<ClipPose> {
    world.get_component::<ClipPose>(named(world, name)).copied()
}

#[test]
fn a_start_makes_each_part_dynamic_and_keeps_its_pose_as_the_clip_pose() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    let before: Vec<_> = PARTS
        .iter()
        .chain(&ANIMATED)
        .map(|bone| transform(&world, bone))
        .collect();
    assert_eq!(start(&mut world, model), Ok(()));
    for bone in PARTS {
        assert_eq!(kind(&world, bone), Some(BodyKind::Dynamic), "{bone}");
        assert_eq!(
            clip_pose(&world, bone),
            Some(ClipPose(transform(&world, bone))),
            "{bone}"
        );
    }
    for bone in ANIMATED {
        assert_eq!(kind(&world, bone), None, "{bone}");
        assert_eq!(clip_pose(&world, bone), None, "{bone}");
    }
    let after: Vec<_> = PARTS
        .iter()
        .chain(&ANIMATED)
        .map(|bone| transform(&world, bone))
        .collect();
    assert_eq!(after, before, "the start moves no bone");
}

#[test]
fn a_second_start_on_a_limp_ragdoll_changes_nothing() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    let hips = named(&world, "Hips");
    let first = clip_pose(&world, "Hips");
    // The physics step moves a limp part.
    world.insert_component(hips, Transform3D::from_xyz(0.0, 0.2, 0.0));
    assert!(start(&mut world, model).is_ok());
    assert_eq!(clip_pose(&world, "Hips"), first);
    assert_eq!(
        transform(&world, "Hips"),
        Transform3D::from_xyz(0.0, 0.2, 0.0)
    );
    assert_eq!(kind(&world, "Hips"), Some(BodyKind::Dynamic));
}

#[test]
fn a_start_needs_a_model_with_a_rig() {
    let mut world = world(true);
    let model = load(&mut world, None);
    let id = model.to_u64();
    assert_eq!(
        start(&mut world, model),
        Err(format!(
            "entity {id} is no model with a physics rig, so it cannot start a ragdoll. Give \
             its model placement a physics_rig."
        ))
    );
    let bone = named(&world, "Hips");
    let bone_id = bone.to_u64();
    assert_eq!(
        start(&mut world, bone),
        Err(format!(
            "entity {bone_id} is no model with a physics rig, so it cannot start a ragdoll. \
             Give its model placement a physics_rig."
        ))
    );
    world.despawn(model);
    assert!(start(&mut world, model).is_err_and(|error| error.contains(&id.to_string())));
}

#[test]
fn a_start_needs_a_joint_on_each_part_below_another_part() {
    let mut world = world(true);
    let rig = rig_of(vec![
        part("Hips", None),
        part("Chest", Some(json!({ "kind": "ball" }))),
        part("LeftArm", None),
    ]);
    let model = load(&mut world, Some(rig));
    assert_eq!(
        start(&mut world, model),
        Err("The part LeftArm has no joint, so this rig cannot start a ragdoll. Add a joint to its \
             part in physics_rig."
            .to_owned())
    );
    for bone in PARTS {
        assert_eq!(kind(&world, bone), Some(BodyKind::Kinematic), "{bone}");
        assert_eq!(clip_pose(&world, bone), None, "{bone}");
    }
}

#[test]
fn a_start_needs_the_ragdoll_plugin() {
    let mut world = world(false);
    let model = load(&mut world, Some(rig_of(Vec::new())));
    assert_eq!(
        start(&mut world, model),
        Err(
            "PhysicsRig needs the ragdoll plugin. Set ragdoll = true in [plugins] of phi.toml."
                .to_owned()
        )
    );
}

#[test]
fn a_rig_with_no_parts_starts_with_no_change() {
    let mut world = world(true);
    let model = load(&mut world, Some(rig_of(Vec::new())));
    assert!(start(&mut world, model).is_ok());
    assert!(world.query::<ClipPose>().is_empty());
}

#[test]
fn the_export_of_a_limp_ragdoll_loads_again_as_an_animated_rig() {
    let mut started = world(true);
    let model = load(&mut started, Some(full_rig()));
    start(&mut started, model).unwrap();
    for bone in PARTS {
        let entity = named(&started, bone);
        started.insert_component(entity, Transform3D::from_xyz(1.0, -0.5, 2.0));
    }
    let exported = export_scene(&started).unwrap();
    let text = serde_json::to_value(&exported).unwrap();
    let entities = text["entities"].as_array().unwrap();
    assert_eq!(entities.len(), 1, "{text}");
    for field in ["body", "collider3d", "joint", "children"] {
        assert!(entities[0].get(field).is_none(), "{field} in {text}");
    }

    let mut loaded = world(true);
    load_scene_into_world(&mut loaded, &exported).unwrap();
    assert!(loaded.query::<ClipPose>().is_empty());
    let model = named(&loaded, "Body");
    for bone in PARTS {
        assert_eq!(kind(&loaded, bone), Some(BodyKind::Kinematic), "{bone}");
        let part = loaded.get_component::<RigPart>(named(&loaded, bone));
        assert_eq!(part.map(|part| part.model), Some(model), "{bone}");
        assert_ne!(
            transform(&loaded, bone).position,
            Vec3::new(1.0, -0.5, 2.0),
            "{bone} has the pose of its file"
        );
    }
}
