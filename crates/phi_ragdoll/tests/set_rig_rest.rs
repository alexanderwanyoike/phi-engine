//! A rig that a reload or an agent sets in a bent clip pose keeps the limits of its file, because
//! the limits are from the rest pose of the model.

mod support;

use phi_core::{Transform3D, World};
use serde_json::json;
use support::figure_scene::{hinge, model, rig, SPINE};
use support::ragdoll_app::{app, command, hold_clip, named, start_ragdoll, Script, DT};

/// The limits of the new rig, in degrees from the rest pose.
const LIMIT: f32 = 5.0;
/// `Sway` at 0.25 s turns Spine 20 degrees around x.
const BENT: f32 = 20.0;
/// The joint solver lets a part go a little past its limit.
const SOLVER_DEGREES: f32 = 1.0;

/// The turn around x of `bone` in its parent, in degrees.
fn turn_x(world: &World, bone: &str) -> f32 {
    let rotation = world
        .get_component::<Transform3D>(named(world, bone))
        .unwrap()
        .rotation;
    (2.0 * rotation.x.atan2(rotation.w)).to_degrees()
}

#[test]
fn a_rig_set_in_a_bent_pose_keeps_the_limits_of_its_file_in_a_limp_start() {
    let mut app = app(
        vec![model([0.0; 3], 1.0, hinge())],
        Script::default(),
        "Sway",
        0.25,
    );
    hold_clip(&mut app.world, "Sway", 0.25);
    app.step_frames(2, DT);
    assert!((turn_x(&app.world, SPINE) - BENT).abs() < 0.1);
    let tight = json!({ "kind": "hinge", "axis": [1, 0, 0], "limits_degrees": [-LIMIT, LIMIT] });
    let id = named(&app.world, "Body").to_u64();
    command(
        &mut app.world,
        json!({ "type": "set_physics_rig", "id": id, "rig": rig(tight) }),
    );
    app.step_frames(1, DT);
    start_ragdoll(&mut app.world);
    app.step_frames(60, DT);
    // Spine keeps its clip pose, so Chest in Hips is the turn of Spine and of Chest.
    let chest = turn_x(&app.world, SPINE) + turn_x(&app.world, "Chest");
    assert!(
        chest.abs() <= LIMIT + SOLVER_DEGREES,
        "Chest is {chest} degrees from the rest pose, past the limit of {LIMIT}"
    );
}
