//! A rig of `phi rig make` falls as a limp ragdoll.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Quat, Stage, Vec3, World};
use phi_engine::animation::AnimationPlugin;
use phi_engine::ragdoll::RagdollPlugin;
use phi_physics::{Physics3DPlugin, PhysicsSettings, PhysicsWorld3D};
use phi_scene::{apply_scene_command, load_scene_into_world, SceneCommand, SceneDocument};
use serde_json::{json, Value};

use super::{
    body, layers, model_server, number, prefab, project, rig_make, spawn_project_prefab,
    spine_model, succeeds, written_rig, BONES, PARTS,
};

const DT: f32 = 1.0 / 60.0;
/// In m/s. The clip holds the parts before the start.
const STILL: f32 = 1.0e-3;
/// The clip holds its last key before the start, so the parts start with no speed of the clip.
const START: u32 = 30;
/// In 6 falls of the tests of the design, all bodies slept in 2.5 to 8.4 seconds.
const STEPS: u32 = 15 * 60;
/// The part above each part with a joint.
const ABOVE: [(&str, &str); 2] = [("Chest", "Hips"), ("Head", "Chest")];

/// A part at the end of one step.
#[derive(Clone, Copy)]
struct Part {
    origin: Vec3,
    centre: Vec3,
    rotation: Quat,
    linear: Vec3,
    angular: Vec3,
    sleeping: bool,
}

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

fn command(world: &mut World, command: Value) {
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command).unwrap();
}

/// The parts of the rig after each step.
#[derive(Default)]
struct Trace(Vec<BTreeMap<String, Part>>);

fn record(world: &mut World) {
    let physics = world.get_resource::<PhysicsWorld3D>();
    let mut parts = BTreeMap::new();
    for name in BONES.split(',') {
        let entity = named(world, name);
        let Some(body) = physics.and_then(|physics| physics.body(entity)) else {
            continue;
        };
        let (origin, centre, rotation) =
            (body.translation(), body.center_of_mass(), body.rotation());
        let (linear, angular) = (body.linvel(), body.angvel());
        parts.insert(
            name.to_owned(),
            Part {
                origin: Vec3::new(origin.x, origin.y, origin.z),
                centre: Vec3::new(centre.x, centre.y, centre.z),
                rotation: Quat::from_xyzw(rotation.x, rotation.y, rotation.z, rotation.w),
                linear: Vec3::new(linear.x, linear.y, linear.z),
                angular: Vec3::new(angular.x, angular.y, angular.z),
                sleeping: body.is_sleeping(),
            },
        );
    }
    world.resource_or_default::<Trace>().0.push(parts);
}

/// The rig of the command on the model with clips, with the clip `Bend` at its last key, over a
/// floor. The ragdoll starts after `START` steps.
fn fall(project: &Path) -> Vec<BTreeMap<String, Part>> {
    let mut app = App::new();
    app.insert_resource(PhysicsSettings {
        layers: layers(),
        ..PhysicsSettings::default()
    });
    app.add_plugin(Physics3DPlugin)
        .add_plugin(AnimationPlugin)
        .add_plugin(RagdollPlugin)
        .insert_resource(Trace::default())
        .add_system(Stage::FixedPostUpdate, record);
    app.world.insert_resource(model_server(project));
    let floor = json!({
        "name": "Floor",
        "transform3d": { "position": [0, -0.5, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
        "body": { "kind": "static" },
        "collider3d": { "shape": { "box": { "half_extents": [20, 0.5, 20] } }, "layers": ["world"] }
    });
    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": 24, "entities": [floor] })).unwrap();
    load_scene_into_world(&mut app.world, &scene).unwrap();
    spawn_project_prefab(&mut app.world, project);
    let id = named(&app.world, "Body").to_u64();
    command(
        &mut app.world,
        json!({ "type": "play_animation", "id": id, "clip": "Bend", "time": 1.0, "loop": false }),
    );
    app.step_frames(START, DT);
    command(&mut app.world, json!({ "type": "start_ragdoll", "id": id }));
    app.step_frames(STEPS, DT);
    let trace = app.world.remove_resource::<Trace>().unwrap().0;
    let [before, held] = [START as usize - 2, START as usize - 1].map(|step| &trace[step]);
    for (name, part) in held {
        assert!(
            part.linear.length() < STILL && part.centre.distance(before[name].centre) < STILL * DT,
            "{name} moves at {} before the start",
            part.linear
        );
    }
    trace.into_iter().skip(START as usize).collect()
}

/// The swing of +Y and the twist around +Y of `part` from `above`, in degrees. The model has no
/// rest rotations, so the rest pose has no turn.
fn swing_and_twist(above: Quat, part: Quat) -> (f32, f32) {
    let mut turn = above.inverse() * part;
    if turn.w < 0.0 {
        turn = -turn;
    }
    let swing = Vec3::Y.angle_between(turn * Vec3::Y).to_degrees();
    let twist = (2.0 * turn.y.atan2(turn.w)).to_degrees();
    (swing, twist)
}

/// Rapier lets a contact sink by a few millimetres when a part hits the floor at 4 m/s.
const SINK: f32 = 0.01;
/// A limb that spins away turns at hundreds of radians per second. The thin capsules of the test
/// model turn at up to 19 rad/s when they hit the floor.
const MOST_SPIN: f32 = 30.0;
/// A limit turns a joint back at no more than 3 rad/s, so a hit can turn it past the limit for a
/// moment. At rest, no joint stays past a limit.
const PAST_A_LIMIT: f32 = 10.0;
const PAST_A_LIMIT_AT_REST: f32 = 0.5;
const GRAVITY: f32 = 9.81;
/// The model stands with its Hips 1 m above the floor.
const LOWEST_START: f32 = 0.9;
/// A capsule that lies on the floor has its centre one radius above it.
const ON_THE_FLOOR: f32 = 0.02;
/// In the step of the hit on the floor at 2.6 m/s, the joint solver of Rapier lets Chest move 12 mm
/// from Hips. In the next step the gap is 0.2 mm again.
const JOINT_GAP: f32 = 0.02;
/// A part with no joint lies away from the part above it.
const JOINT_GAP_AT_REST: f32 = 1.0e-3;

#[test]
fn the_written_rig_falls_as_a_limp_ragdoll() {
    let project = project(
        "fall",
        spine_model::clip_model(),
        &prefab(json!([body("Body")])),
    );
    succeeds(&rig_make(&project, &PARTS));
    let rig = written_rig(&project);
    let rig_parts: BTreeMap<String, &Value> = rig["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|part| (part["bone"].as_str().unwrap().to_owned(), part))
        .collect();
    let trace = fall(&project);
    let last = trace.last().unwrap();
    // The chain falls as one, so each part can be as fast as the highest part in free fall.
    let highest = trace[0]
        .values()
        .map(|part| part.centre.y)
        .fold(0.0, f32::max);
    let free_fall = (2.0 * GRAVITY * highest).sqrt();
    for (name, file_part) in &rig_parts {
        let radius = number(&file_part["shape"]["capsule"]["radius"]) as f32;
        let start = trace[0][name].centre.y;
        let end = last[name].centre.y;
        assert!(
            start > LOWEST_START && end < radius + ON_THE_FLOOR,
            "{name} goes from {start} to {end} and does not fall to the floor"
        );
        for (step, at_step) in trace.iter().enumerate() {
            let part = &at_step[name];
            assert!(
                part.centre.y > radius - SINK,
                "{name} goes into the floor to {} at step {step}",
                part.centre
            );
            assert!(
                part.linear.length() < free_fall && part.angular.length() < MOST_SPIN,
                "{name} moves at {} and turns at {} at step {step}",
                part.linear,
                part.angular
            );
        }
        assert!(last[name].sleeping, "{name} does not sleep in 15 seconds");
    }
    for (name, above) in ABOVE {
        // The anchor is the origin of the part, in the space of the part above at the start.
        let at = |step: &BTreeMap<String, Part>| (step[above], step[name]);
        let (start_above, start_part) = at(&trace[0]);
        let anchor = start_above.rotation.inverse() * (start_part.origin - start_above.origin);
        let gap = |step: &BTreeMap<String, Part>| {
            let (above, part) = at(step);
            part.origin.distance(above.origin + above.rotation * anchor)
        };
        let most = trace.iter().map(gap).fold(0.0, f32::max);
        assert!(
            most < JOINT_GAP && gap(last) < JOINT_GAP_AT_REST,
            "{name} goes {most} m away from {above}, and ends {} m away",
            gap(last)
        );
        let joint = &rig_parts[name]["joint"];
        let swing_limit = number(&joint["swing_degrees"]) as f32;
        let twist_limits = [0, 1].map(|end| number(&joint["twist_degrees"][end]) as f32);
        let past = |at_step: &BTreeMap<String, Part>| {
            let (swing, twist) = swing_and_twist(at_step[above].rotation, at_step[name].rotation);
            let twist_past = (twist_limits[0] - twist).max(twist - twist_limits[1]);
            (swing - swing_limit).max(twist_past)
        };
        let most = trace.iter().map(past).fold(f32::MIN, f32::max);
        assert!(
            trace.iter().all(|step| past(step).is_finite()),
            "{name} has a turn that is not a number"
        );
        assert!(
            most < PAST_A_LIMIT && past(last) < PAST_A_LIMIT_AT_REST,
            "{name} goes {most} degrees past a limit, and ends {} degrees past it",
            past(last)
        );
    }
}
