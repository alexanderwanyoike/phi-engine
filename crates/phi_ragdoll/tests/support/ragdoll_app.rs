//! An app with the physics, the clips and the ragdolls in the order of a project, and a stand-in
//! for the scripts between the physics prepare and the clips.

// Each test binary uses only a part of these helpers.
#![allow(dead_code)]

use std::collections::BTreeMap;

use phi_animation::AnimationPlugin;
use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{App, Entity, Name, Stage, Transform3D, Vec3, World};
use phi_physics::{CharacterMove3D, Physics3DPlugin, PhysicsSettings, PhysicsWorld3D};
use phi_ragdoll::RagdollPlugin;
use phi_scene::{
    apply_scene_command, descendants, load_scene_into_world, world_transform_3d, CharacterBody,
    CollisionLayerNames, GltfLoader, Model, RigPart, SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

use super::figure::figure;

pub const DT: f32 = 1.0 / 60.0;
const MODEL: &str = "assets/models/figure.glb";
pub const PARTS: [&str; 4] = ["Hips", "Chest", "Arm", "Leg"];
/// The bone between Hips and Chest that has no part. The clip turns it.
pub const SPINE: &str = "Spine";

/// One action of a script phase.
pub type Action = Box<dyn Fn(&mut World)>;

/// Stands in for `onFixedUpdate()` and `onUpdate()`. Each fixed step first moves the character
/// `Hero` with `moveAndSlide()` at `velocity`, then runs the actions of the step. `update` runs
/// after the fixed step with that number.
#[derive(Default)]
pub struct Script {
    pub velocity: Vec3,
    pub fixed: BTreeMap<u32, Vec<Action>>,
    pub update: BTreeMap<u32, Vec<Action>>,
    step: u32,
}

impl Script {
    pub fn walking(velocity: Vec3) -> Self {
        Self {
            velocity,
            ..Self::default()
        }
    }
}

/// A bone at one moment of a fixed step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bone {
    pub local: Transform3D,
    pub world: Transform3D,
}

/// All bones of the model at one moment, and the Rapier centre of mass and velocity of each part.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub bones: BTreeMap<String, Bone>,
    pub centres: BTreeMap<String, Vec3>,
    pub linear: BTreeMap<String, Vec3>,
    pub angular: BTreeMap<String, Vec3>,
}

/// The snapshots of each fixed step: after the script, after the clips and after the physics step.
#[derive(Default)]
pub struct Probes {
    pub after_script: Vec<Snapshot>,
    pub after_clip: Vec<Snapshot>,
    pub after_step: Vec<Snapshot>,
}

pub fn transform(position: [f32; 3], scale: f32) -> Value {
    json!({ "position": position, "rotation": [0, 0, 0, 1], "scale": [scale, scale, scale] })
}

/// The bone, the radius of the sphere, its centre in the space of the bone, and the mass of each
/// part.
const SPHERES: [(&str, f32, [f32; 3], f32); 4] = [
    ("Hips", 0.12, [0.0, 0.0, 0.0], 4.0),
    ("Chest", 0.12, [0.0, 0.1, 0.0], 3.0),
    ("Arm", 0.05, [0.0, -0.25, 0.0], 1.0),
    ("Leg", 0.07, [0.0, -0.4, 0.0], 1.5),
];

/// The radius, the centre in the space of the bone, and the mass of the sphere of a part.
pub fn sphere(part: &str) -> (f32, Vec3, f32) {
    let &(_, radius, offset, mass) = SPHERES.iter().find(|sphere| sphere.0 == part).unwrap();
    (radius, Vec3::from_array(offset), mass)
}

/// The centre of the sphere of a part, in the space of its bone.
pub fn offset(part: &str) -> Vec3 {
    sphere(part).1
}

/// A ball joint of Chest.
pub fn ball() -> Value {
    json!({ "kind": "ball", "swing_degrees": 60 })
}

/// A hinge joint of Chest around the axis that the clip turns Spine on.
pub fn hinge() -> Value {
    json!({ "kind": "hinge", "axis": [1, 0, 0], "limits_degrees": [-60, 60] })
}

/// A rig with no damping, so only the velocity and gravity move a part in its first step.
pub fn rig(chest_joint: Value) -> Value {
    let joints = [
        None,
        Some(chest_joint),
        Some(json!({ "kind": "ball", "swing_degrees": 90 })),
        Some(json!({ "kind": "hinge", "axis": [1, 0, 0], "limits_degrees": [-90, 90] })),
    ];
    let parts: Vec<Value> = SPHERES
        .iter()
        .zip(joints)
        .map(|(&(bone, radius, offset, mass), joint)| {
            let mut part = json!({
                "bone": bone,
                "shape": { "sphere": { "radius": radius } },
                "offset": offset,
                "mass": mass
            });
            if let Some(joint) = joint {
                part["joint"] = joint;
            }
            part
        })
        .collect();
    json!({
        "layers": ["parts"],
        "mask": ["world"],
        "linear_damping": 0,
        "angular_damping": 0,
        "parts": parts
    })
}

/// The model `Body` with its rig.
pub fn model(position: [f32; 3], scale: f32, chest_joint: Value) -> Value {
    json!({
        "name": "Body",
        "model": MODEL,
        "transform3d": transform(position, scale),
        "physics_rig": rig(chest_joint)
    })
}

/// The character `Hero`, a capsule from 1 below its entity to 1 above it, with the model at its
/// foot.
pub fn hero(position: [f32; 3], scale: f32, chest_joint: Value) -> Value {
    json!({
        "name": "Hero",
        "transform3d": transform(position, 1.0),
        "character_body": {},
        "collider3d": {
            "shape": { "capsule": { "radius": 0.3, "height": 2 } },
            "layers": ["world"]
        },
        "children": [model([0.0, -1.0, 0.0], scale, chest_joint)]
    })
}

pub fn floor() -> Value {
    json!({
        "name": "Floor",
        "transform3d": transform([0.0, -0.5, 0.0], 1.0),
        "body": { "kind": "static" },
        "collider3d": { "shape": { "box": { "half_extents": [20, 0.5, 20] } }, "layers": ["world"] }
    })
}

/// The app with the scene of `entities`, and the clip `clip` that loops on `Body` from `time`.
pub fn app(entities: Vec<Value>, script: Script, clip: &str, time: f32) -> App {
    let mut app = App::new();
    app.insert_resource(PhysicsSettings {
        layers: CollisionLayerNames::new(vec!["world".into(), "parts".into()]).unwrap(),
        ..PhysicsSettings::default()
    });
    app.add_plugin(Physics3DPlugin)
        .insert_resource(script)
        .insert_resource(Probes::default())
        .add_system(Stage::FixedUpdate, run_fixed_script)
        .add_system(Stage::Update, run_update_script)
        .add_plugin(AnimationPlugin)
        .add_plugin(RagdollPlugin)
        .add_system(Stage::FixedUpdate, |world| {
            let snapshot = snapshot(world);
            world
                .resource_or_default::<Probes>()
                .after_clip
                .push(snapshot);
        })
        .add_system(Stage::FixedPostUpdate, |world| {
            let snapshot = snapshot(world);
            world
                .resource_or_default::<Probes>()
                .after_step
                .push(snapshot);
        });
    let reader = MemoryReader::default();
    reader.insert(MODEL, figure()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    app.world.insert_resource(server);
    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": 24, "entities": entities })).unwrap();
    load_scene_into_world(&mut app.world, &scene).unwrap();
    let id = named(&app.world, "Body").to_u64();
    command(
        &mut app.world,
        json!({ "type": "play_animation", "id": id, "clip": clip, "time": time, "loop": true }),
    );
    app
}

pub fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

/// Applies a command in its JSON form, as RPC and the scripts send it.
pub fn command(world: &mut World, command: Value) {
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command).unwrap();
}

pub fn start_ragdoll(world: &mut World) {
    let id = named(world, "Body").to_u64();
    command(world, json!({ "type": "start_ragdoll", "id": id }));
}

/// An action that starts the ragdoll of `Body`.
pub fn start() -> Action {
    Box::new(start_ragdoll)
}

fn run_fixed_script(world: &mut World) {
    let (step, velocity) = {
        let script = world.resource_or_default::<Script>();
        script.step += 1;
        (script.step, script.velocity)
    };
    if velocity != Vec3::ZERO {
        walk(world, velocity);
    }
    let actions = world
        .resource_or_default::<Script>()
        .fixed
        .remove(&step)
        .unwrap_or_default();
    for action in actions {
        action(world);
    }
    let snapshot = snapshot(world);
    world
        .resource_or_default::<Probes>()
        .after_script
        .push(snapshot);
}

fn run_update_script(world: &mut World) {
    let script = world.resource_or_default::<Script>();
    let step = script.step;
    let actions = script.update.remove(&step).unwrap_or_default();
    for action in actions {
        action(world);
    }
}

/// `moveAndSlide()` of the character `Hero`, which writes the new position back as a script does.
fn walk(world: &mut World, velocity: Vec3) {
    let hero = named(world, "Hero");
    let local = *world.get_component::<Transform3D>(hero).unwrap();
    let settings = *world.get_component::<CharacterBody>(hero).unwrap();
    let mut physics = world.remove_resource::<PhysicsWorld3D>().unwrap();
    let movement = physics.move_and_slide(&CharacterMove3D {
        entity: hero,
        position: local.position,
        rotation: local.rotation,
        velocity,
        settings,
        fixed_dt: DT,
    });
    world.insert_resource(physics);
    let mut moved = local;
    moved.position = movement.unwrap().position;
    world.insert_component(hero, moved);
}

fn snapshot(world: &World) -> Snapshot {
    let model = named(world, "Body");
    let mut snapshot = Snapshot::default();
    let physics = world.get_resource::<PhysicsWorld3D>();
    for entity in descendants(world, model) {
        let Some(name) = world
            .get_component::<Name>(entity)
            .map(|name| name.0.clone())
        else {
            continue;
        };
        let local = *world.get_component::<Transform3D>(entity).unwrap();
        let (scale, rotation, position) = world_transform_3d(world, entity)
            .unwrap()
            .0
            .to_scale_rotation_translation();
        let world_pose = Transform3D {
            position,
            rotation,
            scale,
        };
        snapshot.bones.insert(
            name.clone(),
            Bone {
                local,
                world: world_pose,
            },
        );
        if world.get_component::<RigPart>(entity).is_some() {
            if let Some(body) = physics.and_then(|physics| physics.body(entity)) {
                let (centre, linear, angular) =
                    (body.center_of_mass(), body.linvel(), body.angvel());
                snapshot
                    .centres
                    .insert(name.clone(), Vec3::new(centre.x, centre.y, centre.z));
                snapshot
                    .linear
                    .insert(name.clone(), Vec3::new(linear.x, linear.y, linear.z));
                snapshot
                    .angular
                    .insert(name, Vec3::new(angular.x, angular.y, angular.z));
            }
        }
    }
    snapshot
}

pub fn probes(app: &App) -> &Probes {
    app.world.get_resource::<Probes>().unwrap()
}
