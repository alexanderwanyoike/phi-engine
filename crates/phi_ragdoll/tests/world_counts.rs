//! A ragdoll leaves nothing in the physics world after a stop, a despawn and a scene change
//! (HLDD 7.6).

mod support;

use phi_core::{App, World};
use phi_physics::{PhysicsCounts, PhysicsWorld3D};
use phi_scene::{despawn_tree, load_scene_into_world, SceneDocument};
use serde_json::json;
use support::figure_scene::{ball, floor, hero};
use support::ragdoll_app::{app, named, start_powered, stop, Action, Script, DT};

const START: u32 = 20;
/// The steps of a powered rig before the end of its ragdoll.
const POWERED: u32 = 30;

/// The floor, the character `Hero` and the four parts of the rig, with no joint, because a joint
/// exists only with a dynamic body.
const FIRST: PhysicsCounts = PhysicsCounts {
    bodies: 6,
    colliders: 6,
    joints: 0,
};
const FLOOR: PhysicsCounts = PhysicsCounts {
    bodies: 1,
    colliders: 1,
    joints: 0,
};

fn counts(app: &App) -> PhysicsCounts {
    app.world.get_resource::<PhysicsWorld3D>().unwrap().counts()
}

/// A powered rig that `end` ends in the step `START + POWERED`.
fn powered_rig(end: Action) -> App {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start_powered(1.0)]);
    script.fixed.insert(START + POWERED, vec![end]);
    let mut app = app(
        vec![floor(), hero([0.0, 1.01, 0.0], 1.0, ball())],
        script,
        "Walk",
        0.1,
    );
    app.step_frames(START - 1, DT);
    assert_eq!(counts(&app), FIRST);
    app.step_frames(POWERED, DT);
    let powered = counts(&app);
    assert!(
        powered.bodies > FIRST.bodies && powered.joints > 0,
        "the drives have hidden bodies and joints: {powered:?}"
    );
    app.step_frames(2, DT);
    app
}

fn despawn(name: &'static str) -> Action {
    Box::new(move |world: &mut World| {
        let entity = named(world, name);
        despawn_tree(world, entity);
    })
}

#[test]
fn a_stop_takes_the_drives_and_the_joints_after_its_blend() {
    let app = powered_rig(stop(0.0));
    assert_eq!(counts(&app), FIRST);
}

#[test]
fn a_despawn_of_the_model_or_of_its_character_takes_all_of_the_rig() {
    let app = powered_rig(despawn("Body"));
    let character = PhysicsCounts {
        bodies: 2,
        colliders: 2,
        joints: 0,
    };
    assert_eq!(counts(&app), character);
    let app = powered_rig(despawn("Hero"));
    assert_eq!(counts(&app), FLOOR);
}

#[test]
fn a_scene_change_takes_all_of_the_rig() {
    let app = powered_rig(Box::new(|world: &mut World| {
        let scene: SceneDocument =
            serde_json::from_value(json!({ "version": 24, "entities": [floor()] })).unwrap();
        load_scene_into_world(world, &scene).unwrap();
    }));
    assert_eq!(counts(&app), FLOOR);
}
