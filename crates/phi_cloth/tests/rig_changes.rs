//! A new rig and a despawned bone while the cloth runs.

mod support;

use phi_core::{App, Stage, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, despawn_tree, rest_transform, world_transform_3d, ClipPose, ClothBody,
    InterpolatedPose3D, RigCloth, SceneCommand,
};
use serde_json::{json, Value};

use support::cloth_app::{app, free_bones, named, rig, DT, PINNED_ROWS};
use support::cloth_character::{cape_bones, CAPE_COLUMNS, TAIL_COLUMNS};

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

fn masks(world: &World) -> Vec<Option<Vec<String>>> {
    let body = world
        .get_component::<ClothBody>(named(world, "Body"))
        .unwrap();
    body.pieces.iter().map(|entry| entry.mask.clone()).collect()
}

#[test]
fn a_set_after_a_new_rig_gives_a_piece_that_stays_the_mask_of_its_new_file() {
    let mut app = app("walk", |_| {});
    app.step_frames(30, DT);
    let tune = |app: &mut App| {
        let id = named(&app.world, "Body").to_u64();
        let command =
            json!({ "type": "set_cloth", "id": id, "cloth": "tail_a", "set": { "damping": 3 } });
        apply_scene_command(&mut app.world, serde_json::from_value(command).unwrap()).unwrap();
        app.step_frames(1, DT);
    };

    let mut file = rig();
    file["mask"] = json!(["world", "parts"]);
    file["cloth"][0]["mask"] = json!(["world"]);
    let before = entries(&app.world);
    set_rig(&mut app.world, file);
    app.step_frames(1, DT);
    assert_eq!(entries(&app.world)[0].1, before[0].1, "tail_a stays");
    tune(&mut app);
    assert_eq!(masks(&app.world)[0], Some(vec!["world".to_owned()]));
}

#[test]
fn a_new_grid_of_a_piece_with_the_same_name_makes_its_entry_again() {
    let mut app = app("walk", |_| {});
    app.step_frames(30, DT);
    let before = entries(&app.world);
    let model = named(&app.world, "Body");
    let tail_b = app.world.get_component::<RigCloth>(model).unwrap().pieces[1]
        .bones
        .clone();

    let mut file = rig();
    file["cloth"][1]["pinned_rows"] = json!(PINNED_ROWS + 1);
    set_rig(&mut app.world, file);
    app.step_frames(1, DT);

    let after = entries(&app.world);
    assert_eq!(after[0], before[0]);
    assert!(after[1].1 > before[1].1, "tail_b starts again");
    let now_pinned = &tail_b[PINNED_ROWS * TAIL_COLUMNS..(PINNED_ROWS + 1) * TAIL_COLUMNS];
    for &bone in now_pinned {
        assert!(app.world.get_component::<ClipPose>(bone).is_none());
        assert!(app
            .world
            .get_component::<InterpolatedPose3D>(bone)
            .is_none());
    }
}

#[test]
fn a_new_order_of_the_pieces_keeps_both_entries() {
    let mut app = app("walk", |_| {});
    app.step_frames(30, DT);
    let before = entries(&app.world);

    let mut file = rig();
    file["cloth"].as_array_mut().unwrap().reverse();
    set_rig(&mut app.world, file);
    app.step_frames(1, DT);

    let after = entries(&app.world);
    assert_eq!(after, [before[1].clone(), before[0].clone()]);
    for (bone, particle) in free_bones(&app.world) {
        let place = Vec3::from(world_transform_3d(&app.world, bone).unwrap().0.translation);
        assert!(place.distance(particle) < 1.0e-4, "{place} {particle}");
    }
}

/// The rig with the cape before both tails.
fn rig_with_cape() -> Value {
    let mut file = rig();
    let cape = json!({ "name": "cape", "bones": cape_bones(), "columns": CAPE_COLUMNS });
    file["cloth"].as_array_mut().unwrap().insert(0, cape);
    file
}

/// A command after the pins, as from a script, gives the rig with the cape one time.
fn new_rig_in_the_step(world: &mut World) {
    if world.get_resource::<NewRigSent>().is_none() {
        world.insert_resource(NewRigSent);
        set_rig(world, rig_with_cape());
    }
}

struct NewRigSent;

#[test]
fn a_new_rig_between_the_cloth_systems_moves_no_bone_with_the_shape_of_another_piece() {
    let mut app = app("walk", |app| {
        app.add_system(Stage::FixedUpdate, new_rig_in_the_step);
    });
    app.step_frames(1, DT);
    app.step_frames(1, DT);
    let entries = entries(&app.world);
    let names: Vec<&str> = entries.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(names, ["cape", "tail_a", "tail_b"]);
    for (bone, particle) in free_bones(&app.world) {
        let place = Vec3::from(world_transform_3d(&app.world, bone).unwrap().0.translation);
        assert!(place.distance(particle) < 1.0e-4, "{place} {particle}");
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
