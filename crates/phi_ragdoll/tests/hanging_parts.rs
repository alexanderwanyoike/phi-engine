//! A part whose chain hangs below its joint in the rest pose of the model does not hold its
//! weight. The others do.

mod support;

use phi_core::World;
use phi_scene::HangingPart;
use serde_json::{json, Value};
use support::figure_scene::{ball, model, rig};
use support::ragdoll_app::{app, command, named, Script, DT};

/// The rig of the figure with the sphere of Arm at `arm` in the space of its bone.
fn rig_with_arm(arm: [f32; 3]) -> Value {
    let mut rig = rig(ball());
    rig["parts"][2]["offset"] = json!(arm);
    rig
}

fn hanging(world: &World, bone: &str) -> bool {
    world
        .get_component::<HangingPart>(named(world, bone))
        .is_some()
}

fn loaded(rig: Value) -> phi_core::App {
    let mut body = model([0.0, 2.0, 0.0], 1.0, ball());
    body["physics_rig"] = rig;
    let mut app = app(vec![body], Script::default(), "Walk", 0.0);
    app.step_frames(1, DT);
    app
}

#[test]
fn a_leg_and_an_arm_that_hang_in_the_rest_pose_do_not_hold_their_weight() {
    let a_pose = loaded(rig_with_arm([0.2, -0.2, 0.0]));
    assert!(hanging(&a_pose.world, "Leg"));
    assert!(hanging(&a_pose.world, "Arm"));
    assert!(
        !hanging(&a_pose.world, "Chest"),
        "the spine stands above its joint"
    );
    let t_pose = loaded(rig_with_arm([0.25, 0.0, 0.0]));
    assert!(
        !hanging(&t_pose.world, "Arm"),
        "a level arm holds its weight"
    );
    assert!(hanging(&t_pose.world, "Leg"));
}

#[test]
fn a_new_rig_finds_its_hanging_parts_again() {
    let mut app = loaded(rig_with_arm([0.25, 0.0, 0.0]));
    let id = named(&app.world, "Body").to_u64();
    let rig = rig_with_arm([0.0, -0.25, 0.0]);
    command(
        &mut app.world,
        json!({ "type": "set_physics_rig", "id": id, "rig": rig }),
    );
    app.step_frames(1, DT);
    assert!(hanging(&app.world, "Arm"));
}

#[test]
fn a_part_that_no_longer_hangs_in_a_new_rig_holds_its_weight_again() {
    let mut app = loaded(rig_with_arm([0.0, -0.25, 0.0]));
    assert!(hanging(&app.world, "Arm"));
    let id = named(&app.world, "Body").to_u64();
    let rig = rig_with_arm([0.25, 0.0, 0.0]);
    command(
        &mut app.world,
        json!({ "type": "set_physics_rig", "id": id, "rig": rig }),
    );
    app.step_frames(1, DT);
    assert!(!hanging(&app.world, "Arm"));
}
