//! `SetCloth` turns a piece off and on, changes its values and resets them, and a scale change
//! restarts a piece.

mod support;

use phi_core::{App, Transform3D, Vec3, World};
use phi_physics::{PhysicsCounts, PhysicsWorld3D};
use phi_scene::{
    apply_scene_command, despawn_tree, load_scene_into_world, rest_transform, world_transform_3d,
    ClipPose, ClothBody, ClothBodyPiece, ClothPin, InterpolatedPose3D, RigCloth, SceneCommand,
    SceneDocument,
};
use serde_json::{json, Value};

use support::cloth_app::{app, app_with_no_clip, body, named, DT, PINNED_ROWS};
use support::cloth_character::TAIL_COLUMNS;

const TIP: usize = 30 * TAIL_COLUMNS + 1;

fn set_cloth(world: &mut World, args: Value) {
    let mut command = json!({ "type": "set_cloth", "id": named(world, "Body").to_u64() });
    command
        .as_object_mut()
        .unwrap()
        .extend(args.as_object().unwrap().clone());
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command).unwrap();
}

fn counts(app: &App) -> PhysicsCounts {
    app.world.get_resource::<PhysicsWorld3D>().unwrap().counts()
}

fn entries(world: &World) -> Vec<ClothBodyPiece> {
    let body = world.get_component::<ClothBody>(named(world, "Body"));
    body.map(|body| body.pieces.clone()).unwrap_or_default()
}

fn entry(world: &World, name: &str) -> Option<ClothBodyPiece> {
    entries(world).into_iter().find(|entry| entry.name == name)
}

fn names(world: &World) -> Vec<String> {
    entries(world).into_iter().map(|entry| entry.name).collect()
}

/// The distance of the tip of a piece from its place in the rest shape at the build.
fn tip_from_rest(entry: &ClothBodyPiece) -> f32 {
    entry.positions[TIP].distance(entry.rest_positions[TIP])
}

fn free_bones_of(world: &World, index: usize) -> Vec<phi_core::Entity> {
    let cloth = world
        .get_component::<RigCloth>(named(world, "Body"))
        .unwrap();
    cloth.pieces[index].bones[PINNED_ROWS * TAIL_COLUMNS..].to_vec()
}

fn move_body(world: &mut World, by: Vec3, scale: Vec3) {
    let model = named(world, "Body");
    let mut transform = *world.get_component::<Transform3D>(model).unwrap();
    transform.position += by;
    transform.scale = scale;
    world.insert_component(model, transform);
}

#[test]
fn enabled_set_reset_a_despawn_and_a_scene_change_give_the_counts_of_the_first_state() {
    let mut app = app("walk", |_| {});
    app.step_frames(10, DT);
    let first = counts(&app);

    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": false }),
    );
    app.step_frames(1, DT);
    assert_eq!(names(&app.world), ["tail_b"]);
    assert!(counts(&app).bodies < first.bodies, "{:?}", counts(&app));
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": true }),
    );
    app.step_frames(1, DT);
    assert_eq!(names(&app.world), ["tail_a", "tail_b"]);
    assert_eq!(counts(&app), first, "on again");

    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_b", "set": { "damping": 2 } }),
    );
    app.step_frames(1, DT);
    assert_eq!(counts(&app), first, "a set");
    set_cloth(&mut app.world, json!({ "cloth": "tail_b", "reset": true }));
    app.step_frames(1, DT);
    assert_eq!(counts(&app), first, "a reset");

    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": 25, "entities": [body()] })).unwrap();
    load_scene_into_world(&mut app.world, &scene).unwrap();
    app.step_frames(10, DT);
    assert_eq!(counts(&app), first, "a scene change");

    let model = named(&app.world, "Body");
    despawn_tree(&mut app.world, model);
    app.step_frames(1, DT);
    let none = PhysicsCounts {
        bodies: 0,
        colliders: 0,
        joints: 0,
    };
    assert_eq!(counts(&app), none, "a despawn");
}

#[test]
fn enabled_false_and_true_in_one_phase_restart_the_piece_at_the_new_place() {
    let mut app = app("idle", |_| {});
    app.step_frames(60, DT);
    let build = entry(&app.world, "tail_a").unwrap().build;
    move_body(&mut app.world, Vec3::new(5.0, 0.0, 0.0), Vec3::ONE);
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": false }),
    );
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": true }),
    );
    app.step_frames(1, DT);

    let tail_a = entry(&app.world, "tail_a").unwrap();
    assert!(tail_a.build > build);
    assert!(!tail_a.keeps_particles);
    assert!(tip_from_rest(&tail_a) < 0.05, "{}", tip_from_rest(&tail_a));
    assert!(tail_a.rest_positions[TIP].x > 4.0, "at the new place");
    let tail_b = entry(&app.world, "tail_b").unwrap();
    assert!(tip_from_rest(&tail_b) > 1.0, "the other piece stays behind");
}

#[test]
fn enabled_false_on_a_model_with_no_clip_shows_the_rest_pose() {
    let mut app = app_with_no_clip(body(), |_| {}, |_| {});
    app.step_frames(60, DT);
    let bones = free_bones_of(&app.world, 0);
    let moved = bones.iter().any(|&bone| {
        app.world.get_component::<Transform3D>(bone).copied() != rest_transform(&app.world, bone)
    });
    assert!(moved, "the cloth moves the free bones");

    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": false }),
    );
    app.step_frames(1, DT);
    for &bone in &bones {
        assert_eq!(
            app.world.get_component::<Transform3D>(bone).copied(),
            rest_transform(&app.world, bone)
        );
        assert!(app.world.get_component::<ClipPose>(bone).is_none());
        assert!(app
            .world
            .get_component::<InterpolatedPose3D>(bone)
            .is_none());
    }
    app.step_frames(5, DT);
    assert_eq!(names(&app.world), ["tail_b"]);

    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": true }),
    );
    app.step_frames(1, DT);
    assert_eq!(names(&app.world), ["tail_a", "tail_b"]);
    for &bone in &bones {
        assert!(app.world.get_component::<ClipPose>(bone).is_some());
    }
}

/// The largest distance between the particles of two runs.
fn gap(first: &App, second: &App) -> f32 {
    entries(&first.world)
        .iter()
        .zip(entries(&second.world))
        .flat_map(|(a, b)| {
            a.positions
                .iter()
                .zip(b.positions)
                .map(|(a, b)| a.distance(b))
                .collect::<Vec<_>>()
        })
        .fold(0.0, f32::max)
}

#[test]
fn set_keeps_the_positions_and_the_velocities_of_the_particles() {
    let mut set = app("walk", |_| {});
    let mut same = app("walk", |_| {});
    let mut restarted = app("walk", |_| {});
    for app in [&mut set, &mut same, &mut restarted] {
        app.step_frames(30, DT);
    }
    let build = entry(&set.world, "tail_a").unwrap().build;
    // The value of the file, so the steps stay the same if the particles stay.
    set_cloth(
        &mut set.world,
        json!({ "cloth": "tail_a", "set": { "damping": 4 } }),
    );
    set_cloth(
        &mut restarted.world,
        json!({ "cloth": "tail_a", "enabled": false }),
    );
    set_cloth(
        &mut restarted.world,
        json!({ "cloth": "tail_a", "enabled": true }),
    );
    for app in [&mut set, &mut same, &mut restarted] {
        app.step_frames(10, DT);
    }
    let tail_a = entry(&set.world, "tail_a").unwrap();
    assert!(tail_a.build > build);
    assert!(tail_a.keeps_particles);
    assert!(gap(&set, &same) < 1.0e-4, "{}", gap(&set, &same));
    assert!(gap(&restarted, &same) > 0.01, "{}", gap(&restarted, &same));

    set_cloth(
        &mut set.world,
        json!({ "cloth": "tail_a", "set": { "damping": 0.5 } }),
    );
    set.step_frames(30, DT);
    same.step_frames(30, DT);
    assert_eq!(entry(&set.world, "tail_a").unwrap().damping, 0.5);
    // The pins of the walk hold most of each tail, so a new damping moves the particles by mm.
    let changed = gap(&set, &same);
    assert!(
        changed > 1.0e-3,
        "the new damping changes the steps: {changed}"
    );
}

#[test]
fn set_on_a_piece_that_is_off_keeps_the_values_for_the_next_start() {
    let mut app = app("idle", |_| {});
    app.step_frames(10, DT);
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_b", "enabled": false }),
    );
    app.step_frames(1, DT);
    let set = json!({ "stretch_stiffness": 0.5, "mass": 0.7, "mask": ["world", "parts"] });
    set_cloth(&mut app.world, json!({ "cloth": "tail_b", "set": set }));
    app.step_frames(1, DT);
    assert_eq!(names(&app.world), ["tail_a"]);

    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_b", "enabled": true }),
    );
    app.step_frames(1, DT);
    let tail_b = entry(&app.world, "tail_b").unwrap();
    assert_eq!(tail_b.stretch_stiffness, 0.5);
    assert_eq!(tail_b.mass, 0.7);
    assert_eq!(
        tail_b.mask,
        Some(vec!["world".to_owned(), "parts".to_owned()])
    );
    assert_eq!(entry(&app.world, "tail_a").unwrap().mass, 0.2);
}

#[test]
fn reset_of_a_quarantined_piece_restarts_it() {
    let mut app = app_with_no_clip(body(), |_| {}, |_| {});
    app.step_frames(10, DT);
    let collar = named(&app.world, "TailA_0_1");
    let good = *app.world.get_component::<Transform3D>(collar).unwrap();
    let mut broken = good;
    broken.position = Vec3::NAN;
    app.world.insert_component(collar, broken);
    app.step_frames(1, DT);
    app.world.insert_component(collar, good);
    app.step_frames(5, DT);
    let stopped = entry(&app.world, "tail_a").unwrap().positions;
    app.step_frames(5, DT);
    assert_eq!(
        entry(&app.world, "tail_a").unwrap().positions,
        stopped,
        "the piece stops"
    );

    set_cloth(&mut app.world, json!({ "cloth": "tail_a", "reset": true }));
    app.step_frames(1, DT);
    let tail_a = entry(&app.world, "tail_a").unwrap();
    assert_ne!(tail_a.positions, stopped);
    assert!(tail_a.positions.iter().all(|place| place.is_finite()));
    assert!(tip_from_rest(&tail_a) < 0.05, "{}", tip_from_rest(&tail_a));
}

#[test]
fn a_scale_change_and_a_scale_of_0_and_back_restart_the_piece() {
    let mut app = app("idle", |_| {});
    app.step_frames(30, DT);
    let edge = |entry: &ClothBodyPiece| {
        entry.rest_positions[0].distance(entry.rest_positions[TAIL_COLUMNS])
    };
    let first = entry(&app.world, "tail_a").unwrap();

    move_body(&mut app.world, Vec3::ZERO, Vec3::splat(1.005));
    app.step_frames(1, DT);
    assert_eq!(
        entry(&app.world, "tail_a").unwrap().build,
        first.build,
        "a scale change of 0.5 %"
    );

    move_body(&mut app.world, Vec3::ZERO, Vec3::splat(1.5));
    app.step_frames(1, DT);
    let scaled = entry(&app.world, "tail_a").unwrap();
    assert!(scaled.build > first.build);
    assert!(
        (edge(&scaled) / edge(&first) - 1.5).abs() < 1.0e-3,
        "the rest lengths have the scale"
    );

    move_body(&mut app.world, Vec3::ZERO, Vec3::new(1.0, 0.0, 1.0));
    app.step_frames(1, DT);
    assert!(names(&app.world).is_empty(), "{:?}", names(&app.world));
    for &bone in &free_bones_of(&app.world, 0) {
        assert!(app.world.get_component::<ClipPose>(bone).is_none());
    }
    app.step_frames(5, DT);

    move_body(&mut app.world, Vec3::ZERO, Vec3::ONE);
    app.step_frames(1, DT);
    let again = entry(&app.world, "tail_a").unwrap();
    assert!(again.build > scaled.build);
    assert!((edge(&again) / edge(&first) - 1.0).abs() < 1.0e-3);
    assert!(again.positions.iter().all(|place| place.is_finite()));
    assert_eq!(names(&app.world), ["tail_a", "tail_b"]);
}

#[test]
fn the_piece_that_runs_keeps_its_own_pins_while_the_other_piece_is_off() {
    let mut app = app("walk", |_| {});
    app.step_frames(10, DT);
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": false }),
    );
    app.step_frames(5, DT);
    let model = named(&app.world, "Body");
    let cloth = app.world.get_component::<RigCloth>(model).unwrap();
    let places: Vec<ClothPin> = cloth.pieces[1].bones[..PINNED_ROWS * TAIL_COLUMNS]
        .iter()
        .map(|&bone| {
            let place = world_transform_3d(&app.world, bone).unwrap().0.translation;
            ClothPin::Target(Vec3::from(place))
        })
        .collect();
    assert_eq!(entry(&app.world, "tail_b").unwrap().pins, places);
}

#[test]
fn a_piece_that_is_off_before_its_first_step_gives_its_bones_to_the_clip() {
    let mut app = app("walk", |_| {});
    set_cloth(
        &mut app.world,
        json!({ "cloth": "tail_a", "enabled": false }),
    );
    app.step_frames(10, DT);
    assert_eq!(names(&app.world), ["tail_b"]);
    for &bone in &free_bones_of(&app.world, 0) {
        assert!(app.world.get_component::<ClipPose>(bone).is_none());
        assert_eq!(
            app.world.get_component::<Transform3D>(bone).copied(),
            rest_transform(&app.world, bone)
        );
    }
}
