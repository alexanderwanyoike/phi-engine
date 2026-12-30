//! The rest shape and the target pins of cloth follow the clip (sections 6.2 and 7.1 of the cloth
//! design).

mod support;

use std::collections::BTreeMap;

use phi_core::{App, Stage, Transform3D, World};
use phi_scene::{
    rest_transform, spawn_prefab, ClothBody, ClothPin, PrefabDocument, PrefabInstanceNode,
    PrefabLibrary, RigCloth,
};
use serde_json::json;

use support::cloth_app::{
    app, app_with, bone_places, named, particles, play, rig, DT, MODEL, PINNED_ROWS,
};
use support::cloth_character::{TAIL_COLUMNS, TAIL_ROWS};

const PINNED: usize = PINNED_ROWS * TAIL_COLUMNS;

#[test]
fn after_two_seconds_still_each_row_hangs_below_the_row_above() {
    let mut app = app("idle", |_| {});
    app.step_frames(1, DT);
    let rest: Vec<Vec<_>> = app
        .world
        .get_component::<ClothBody>(named(&app.world, "Body"))
        .unwrap()
        .pieces
        .iter()
        .map(|piece| piece.rest_positions.clone())
        .collect();
    app.step_frames(119, DT);
    for (tail, rest) in particles(&app.world).into_iter().zip(rest) {
        // The rest shape hangs straight down, so a still model keeps it.
        for (particle, rest) in tail.iter().zip(&rest) {
            let side = (*particle - *rest) * phi_core::Vec3::new(1.0, 0.0, 1.0);
            assert!(side.length() < 1.0e-3, "{particle} {rest}");
        }
        assert_eq!(tail.len(), TAIL_ROWS * TAIL_COLUMNS);
        for row in 1..TAIL_ROWS {
            for column in 0..TAIL_COLUMNS {
                let (above, below) = (
                    tail[(row - 1) * TAIL_COLUMNS + column],
                    tail[row * TAIL_COLUMNS + column],
                );
                let edge = above.y - below.y;
                assert!(
                    (edge - 0.025).abs() < 0.025 * 0.05,
                    "row {row} column {column}: {below} {above}"
                );
            }
        }
    }
}

/// The steps in which a pinned particle was not at the world position of its bone after the
/// step, bit for bit.
#[derive(Default)]
struct Misses(Vec<String>);

fn count_misses(world: &mut World) {
    let model = named(world, "Body");
    let Some(body) = world.get_component::<ClothBody>(model) else {
        let miss = "no cloth entry after the step".to_owned();
        world.resource_or_default::<Misses>().0.push(miss);
        return;
    };
    let pieces = body.pieces.clone();
    let places = bone_places(world, model);
    let mut misses = Vec::new();
    for (piece, places) in pieces.iter().zip(places) {
        let pinned = piece.positions.iter().zip(&places).take(PINNED);
        for (index, (particle, place)) in pinned.enumerate() {
            if particle.to_array().map(f32::to_bits) != place.to_array().map(f32::to_bits) {
                misses.push(format!("{} {index}: {particle} {place}", piece.name));
            }
        }
    }
    world.resource_or_default::<Misses>().0.extend(misses);
}

#[test]
fn in_each_step_of_each_clip_the_pinned_particles_are_at_their_bones() {
    for clip in ["idle", "walk", "turn", "jump"] {
        let mut app = app(clip, |app| {
            app.add_system(Stage::FixedPostUpdate, count_misses);
        });
        app.step_frames(90, DT);
        let misses = &app.world.resource_or_default::<Misses>().0;
        assert!(
            misses.is_empty(),
            "{clip}: {} misses, such as {:?}",
            misses.len(),
            &misses[..misses.len().min(3)]
        );
    }
}

#[test]
fn a_pinned_bone_away_from_its_rest_place_does_not_change_the_rest_lengths() {
    // It stands in for a clip that moves the second bone of the first tail.
    let move_bone = |world: &mut World| {
        let model = named(world, "Body");
        let moved = world.get_component::<RigCloth>(model).unwrap().pieces[0].bones[1];
        let mut transform = rest_transform(world, moved).unwrap();
        transform.position.x += 0.05;
        world.insert_component::<Transform3D>(moved, transform);
    };
    let mut app = app_with(
        "idle",
        |app| {
            app.add_system(Stage::FixedUpdate, move_bone);
        },
        |_| {},
    );
    app.step_frames(1, DT);
    let model = named(&app.world, "Body");

    let cloth = app.world.get_component::<RigCloth>(model).unwrap().clone();
    let body = app.world.get_component::<ClothBody>(model).unwrap().clone();
    let (bones, entry) = (&cloth.pieces[0].bones, &body.pieces[0]);
    let rest = |index: usize| rest_transform(&app.world, bones[index]).unwrap().position;
    for (a, b) in [(0, 1), (1, 2), (1, 4), (0, 4), (1, 7)] {
        let length = entry.rest_positions[a].distance(entry.rest_positions[b]);
        assert!(
            (length - rest(a).distance(rest(b))).abs() < 1.0e-6,
            "{a} {b}"
        );
    }
    let ClothPin::Target(pin) = entry.pins[1] else {
        panic!("a pin with no dynamic body above it is a target");
    };
    assert!(
        pin.distance(entry.rest_positions[1]) > 0.04,
        "the pin follows the bone"
    );
}

fn prefab_library() -> PrefabLibrary {
    let prefab = json!({
        "version": 25,
        "root": { "name": "Late", "children": [{ "name": "Late body", "model": MODEL, "physics_rig": rig() }] }
    });
    let prefab: PrefabDocument = serde_json::from_value(prefab).unwrap();
    PrefabLibrary::new(BTreeMap::from([("prefabs/late.pfb".to_owned(), prefab)])).unwrap()
}

/// The fixed step of each event of the late model.
#[derive(Default)]
struct Late {
    step: u32,
    spawned: Option<u32>,
    entry: Option<u32>,
}

#[test]
fn a_prefab_that_spawns_after_the_physics_step_gets_its_entry_in_the_next_fixed_update() {
    let mut app = app("idle", |app: &mut App| {
        app.add_system(Stage::FixedUpdate, |world| {
            let step = world.resource_or_default::<Late>().step;
            let late = world
                .query::<phi_core::Name>()
                .into_iter()
                .find(|(_, name)| name.0 == "Late body")
                .map(|(entity, _)| entity);
            let has_entry =
                late.is_some_and(|entity| world.get_component::<ClothBody>(entity).is_some());
            let records = world.resource_or_default::<Late>();
            if has_entry && records.entry.is_none() {
                records.entry = Some(step);
            }
        });
        // It stands in for `onTriggerEnter()`.
        app.add_system(Stage::FixedPostUpdate, |world| {
            let records = world.resource_or_default::<Late>();
            records.step += 1;
            if records.step == 10 {
                records.spawned = Some(10);
                let instance: PrefabInstanceNode =
                    serde_json::from_value(json!({ "prefab": "prefabs/late.pfb" })).unwrap();
                spawn_prefab(world, &prefab_library(), &instance, None).unwrap();
            }
        });
    });
    app.step_frames(20, DT);
    let late = app.world.resource_or_default::<Late>();
    assert_eq!(late.spawned, Some(10));
    assert_eq!(
        late.entry,
        Some(10),
        "the entry comes in the FixedUpdate after the spawn"
    );
}

#[test]
fn the_free_rows_of_a_still_model_that_sleeps_follow_a_new_walk() {
    let mut app = app("idle", |_| {});
    app.step_frames(1, DT);
    let mut last = particles(&app.world);
    let mut still_steps = 0;
    for _ in 0..600 {
        app.step_frames(1, DT);
        let now = particles(&app.world);
        still_steps = if now == last { still_steps + 1 } else { 0 };
        last = now;
        if still_steps == 10 {
            break;
        }
    }
    assert_eq!(
        still_steps, 10,
        "the cloth sleeps while the model stands still"
    );
    let tip = TAIL_ROWS * TAIL_COLUMNS - 2;
    let asleep = last[0][tip];

    play(&mut app.world, "walk");
    app.step_frames(30, DT);
    let walking = particles(&app.world)[0][tip];
    assert!(walking.distance(asleep) > 0.005, "{asleep} {walking}");
}
