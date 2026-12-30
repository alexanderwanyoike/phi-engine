//! A new rig and a despawned bone while the cloth runs.

mod support;

use phi_core::{Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, despawn_tree, rest_transform, world_transform_3d, ClipPose, ClothBody,
    RagdollsEnabled, RigCloth, SceneCommand,
};
use serde_json::json;

use support::cloth_app::{app, named, rig, DT, PINNED_ROWS};
use support::cloth_character::TAIL_COLUMNS;

fn entries(world: &World) -> Vec<(String, u64, usize)> {
    let body = world
        .get_component::<ClothBody>(named(world, "Body"))
        .unwrap();
    body.pieces
        .iter()
        .map(|piece| (piece.name.clone(), piece.build, piece.positions.len()))
        .collect()
}

#[test]
fn a_new_rig_with_one_piece_less_gives_the_other_bones_back_to_the_clip() {
    let mut app = app("idle", |_| {});
    app.world.insert_resource(RagdollsEnabled);
    app.step_frames(30, DT);
    let model = named(&app.world, "Body");
    let tail_b = app.world.get_component::<RigCloth>(model).unwrap().pieces[1]
        .bones
        .clone();

    let mut file = rig();
    file["cloth"].as_array_mut().unwrap().pop();
    let command = json!({ "type": "set_physics_rig", "id": model.to_u64(), "rig": file });
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(&mut app.world, command).unwrap();
    app.step_frames(1, DT);

    let entries = entries(&app.world);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].0, "tail_a");
    assert!(entries[0].1 > 1, "the piece starts again with a new build");
    for &bone in &tail_b[PINNED_ROWS * TAIL_COLUMNS..] {
        assert!(app.world.get_component::<ClipPose>(bone).is_none());
        assert_eq!(
            app.world.get_component::<Transform3D>(bone).copied(),
            rest_transform(&app.world, bone),
            "the clip owns the bone again"
        );
    }
}

#[test]
fn a_despawned_bone_stops_no_step() {
    let mut app = app("walk", |_| {});
    app.step_frames(10, DT);
    for name in ["TailA_0_1", "TailB_12_1"] {
        let bone = named(&app.world, name);
        despawn_tree(&mut app.world, bone);
    }
    app.step_frames(10, DT);
    assert_eq!(entries(&app.world).len(), 2);
    // The other free bones of the piece follow their particles.
    let tip = named(&app.world, "TailB_30_1");
    let body = app
        .world
        .get_component::<ClothBody>(named(&app.world, "Body"))
        .unwrap();
    let particle = body.pieces[1].positions[30 * TAIL_COLUMNS + 1];
    let place = Vec3::from(world_transform_3d(&app.world, tip).unwrap().0.translation);
    assert!(place.distance(particle) < 1.0e-4, "{place} {particle}");
}
