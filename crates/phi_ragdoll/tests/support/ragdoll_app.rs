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
    apply_scene_command, load_scene_into_world, CharacterBody, CollisionLayerNames, GltfLoader,
    Model, SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

use super::figure::figure;
use super::figure_scene::MODEL;
use super::probes::{snapshot, Probes};

pub const DT: f32 = 1.0 / 60.0;

/// One action of a script phase.
pub type Action = Box<dyn Fn(&mut World)>;

/// Stands in for `onFixedUpdate()`, `onTriggerEnter()` and `onUpdate()`. Each fixed step first
/// moves the character `Hero` with `moveAndSlide()` at `velocity`, then runs the actions of the
/// step. `physics` runs after the physics step with that number, and `update` after the fixed
/// step.
#[derive(Default)]
pub struct Script {
    pub velocity: Vec3,
    pub fixed: BTreeMap<u32, Vec<Action>>,
    pub physics: BTreeMap<u32, Vec<Action>>,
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
        .add_system(Stage::FixedPostUpdate, run_physics_script)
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
    find_named(world, name).unwrap_or_else(|| panic!("no entity has the name {name}"))
}

pub fn find_named(world: &World, name: &str) -> Option<Entity> {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found.map(|(entity, _)| entity)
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

/// An action that starts the parts of `Body` from the part on `bone` down.
pub fn start_from(bone: &'static str) -> Action {
    Box::new(move |world| {
        let id = named(world, "Body").to_u64();
        command(
            world,
            json!({ "type": "start_ragdoll", "id": id, "from": bone }),
        );
    })
}

/// An action that starts the ragdoll of `Body` with `strength`.
pub fn start_powered(strength: f32) -> Action {
    Box::new(move |world| {
        let id = named(world, "Body").to_u64();
        command(
            world,
            json!({ "type": "start_ragdoll", "id": id, "strength": strength }),
        );
    })
}

/// An action that starts the parts of `Body` from the part on `bone` down with `strength`.
pub fn start_powered_from(bone: &'static str, strength: f32) -> Action {
    Box::new(move |world| {
        let id = named(world, "Body").to_u64();
        command(
            world,
            json!({ "type": "start_ragdoll", "id": id, "from": bone, "strength": strength }),
        );
    })
}

/// An action that pushes the part on `bone` at its centre of mass.
pub fn hit(bone: &'static str, impulse: Vec3) -> Action {
    Box::new(move |world| {
        let id = named(world, bone).to_u64();
        command(
            world,
            json!({ "type": "apply_impulse", "id": id, "impulse": impulse }),
        );
    })
}

/// Holds the clip of `Body` at `time` with a speed of 0.
pub fn hold_clip(world: &mut World, clip: &str, time: f32) {
    let id = named(world, "Body").to_u64();
    command(
        world,
        json!({ "type": "play_animation", "id": id, "clip": clip, "time": time, "speed": 0, "loop": true }),
    );
}

pub fn stop_ragdoll(world: &mut World, blend: f32) {
    let id = named(world, "Body").to_u64();
    command(
        world,
        json!({ "type": "stop_ragdoll", "id": id, "blend": blend }),
    );
}

/// An action that stops the ragdoll of `Body` with a blend of `blend` seconds.
pub fn stop(blend: f32) -> Action {
    Box::new(move |world| stop_ragdoll(world, blend))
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

fn run_physics_script(world: &mut World) {
    let script = world.resource_or_default::<Script>();
    let step = script.step;
    let actions = script.physics.remove(&step).unwrap_or_default();
    for action in actions {
        action(world);
    }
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
