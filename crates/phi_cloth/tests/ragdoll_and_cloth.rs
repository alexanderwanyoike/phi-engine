//! A model with parts and cloth: the ragdoll starts and stops, and the cloth keeps its bones.

mod support;

use phi_core::{Entity, World};
use phi_ragdoll::RagdollPlugin;
use phi_scene::{apply_scene_command, ClipPose, InterpolatedPose3D, RigPart, SceneCommand};
use serde_json::{json, Value};

use support::cloth_app::{app_of, body, free_bones, named, rig, DT};

fn command(world: &mut World, command: Value) {
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command).unwrap();
}

/// Each free bone of the cloth has its clip pose and its pose history.
fn assert_cloth_keeps_its_bones(world: &World, moment: &str) {
    for (bone, _) in free_bones(world) {
        assert!(world.get_component::<ClipPose>(bone).is_some(), "{moment}");
        assert!(
            world.get_component::<InterpolatedPose3D>(bone).is_some(),
            "{moment}"
        );
    }
}

#[test]
fn a_ragdoll_that_starts_and_stops_leaves_the_bones_of_the_cloth_alone() {
    let mut file = rig();
    file["layers"] = json!(["parts"]);
    file["mask"] = json!(["world", "cloth"]);
    for piece in file["cloth"].as_array_mut().unwrap() {
        piece["layers"] = json!(["cloth"]);
    }
    file["parts"] = json!([{ "bone": "Torso", "shape": { "box": { "half_extents": [0.2, 0.3, 0.1] } }, "mass": 10 }]);
    let mut node = body();
    node["physics_rig"] = file;
    let mut app = app_of(
        node,
        "walk",
        |app| {
            app.add_plugin(RagdollPlugin);
        },
        |_| {},
    );
    let model = named(&app.world, "Body");
    let torso = named(&app.world, "Torso");
    let id = model.to_u64();
    app.step_frames(20, DT);
    assert_cloth_keeps_its_bones(&app.world, "before the start");

    command(&mut app.world, json!({ "type": "start_ragdoll", "id": id }));
    app.step_frames(20, DT);
    assert!(
        app.world.get_component::<ClipPose>(torso).is_some(),
        "the part started"
    );
    assert_cloth_keeps_its_bones(&app.world, "during the ragdoll");

    command(
        &mut app.world,
        json!({ "type": "stop_ragdoll", "id": id, "blend": 0.2 }),
    );
    app.step_frames(30, DT);
    assert!(
        app.world.get_component::<ClipPose>(torso).is_none(),
        "the part stopped"
    );
    assert!(is_part(&app.world, torso, model));
    assert_cloth_keeps_its_bones(&app.world, "after the stop");
}

fn is_part(world: &World, bone: Entity, model: Entity) -> bool {
    world
        .get_component::<RigPart>(bone)
        .is_some_and(|part| part.model == model)
}
