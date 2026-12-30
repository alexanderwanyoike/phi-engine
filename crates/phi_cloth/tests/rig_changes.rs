//! A new rig and a despawned bone while the cloth runs.

mod support;

use phi_core::{Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, despawn_tree, rest_transform, world_transform_3d, ClipPose, ClothBody,
    RigCloth, SceneCommand,
};
use serde_json::{json, Value};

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

fn set_rig(world: &mut World, file: Value) {
    let id = named(world, "Body").to_u64();
    let command = json!({ "type": "set_physics_rig", "id": id, "rig": file });
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command).unwrap();
}

#[test]
fn a_new_rig_with_one_piece_less_gives_its_bones_back_to_the_clip_and_keeps_the_other_piece() {
    let mut app = app("idle", |_| {});
    app.step_frames(30, DT);
    let model = named(&app.world, "Body");
    let tail_b = app.world.get_component::<RigCloth>(model).unwrap().pieces[1]
        .bones
        .clone();
    let before = entries(&app.world);

    let mut file = rig();
    file["cloth"].as_array_mut().unwrap().pop();
    set_rig(&mut app.world, file);
    app.step_frames(1, DT);

    let left = entries(&app.world);
    assert_eq!(left, before[..1], "the piece that stays keeps its entry");
    for &bone in &tail_b[PINNED_ROWS * TAIL_COLUMNS..] {
        assert!(app.world.get_component::<ClipPose>(bone).is_none());
        assert_eq!(
            app.world.get_component::<Transform3D>(bone).copied(),
            rest_transform(&app.world, bone),
            "the clip owns the bone again"
        );
    }

    set_rig(&mut app.world, rig());
    app.step_frames(1, DT);
    let again = entries(&app.world);
    assert_eq!(again[0], left[0]);
    assert_eq!(again[1].0, "tail_b");
    assert!(
        again[1].1 > before[1].1,
        "a build number never comes two times"
    );
}

#[test]
fn a_new_rig_restarts_only_the_piece_that_it_changes() {
    let mut app = app("walk", |_| {});
    app.step_frames(30, DT);
    let before = entries(&app.world);

    let mut file = rig();
    file["cloth"][1]["damping"] = json!(2);
    set_rig(&mut app.world, file);
    app.step_frames(1, DT);

    let after = entries(&app.world);
    assert_eq!(
        after[0], before[0],
        "the piece that did not change keeps its entry"
    );
    assert!(after[1].1 > before[1].1, "the changed piece starts again");
    let body = app
        .world
        .get_component::<ClothBody>(named(&app.world, "Body"))
        .unwrap();
    assert_eq!(body.pieces[1].damping, 2.0);
    assert!(!body.pieces[1].keeps_particles);
}

#[test]
fn a_new_mask_of_the_rig_restarts_the_pieces_with_no_mask_of_their_own() {
    let mut app = app("walk", |_| {});
    app.step_frames(30, DT);
    let before = entries(&app.world);

    let mut file = rig();
    file["mask"] = json!(["world", "parts"]);
    set_rig(&mut app.world, file);
    app.step_frames(1, DT);

    let after = entries(&app.world);
    assert!(after[0].1 > before[1].1, "tail_a starts again");
    assert!(after[1].1 > after[0].1, "tail_b starts again");
    let body = app
        .world
        .get_component::<ClothBody>(named(&app.world, "Body"))
        .unwrap();
    let masks: Vec<_> = body.pieces.iter().map(|entry| entry.mask.clone()).collect();
    let mask = Some(vec!["world".to_owned(), "parts".to_owned()]);
    assert_eq!(masks, [mask.clone(), mask]);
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
