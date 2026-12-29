//! A powered rig follows its walk, and comes back from a hit with no slow swing of the body.

use std::collections::BTreeMap;

use phi_core::{App, Quat, Vec3};
use phi_scene::world_transform_3d;
use serde_json::json;

use super::{build, command, named, step, DT, WALK_STEPS};

const PARTS: [&str; 7] = [
    "Hips", "Spine", "Head", "ArmLeft", "ArmRight", "LegLeft", "LegRight",
];
/// The parts that the clip keeps upright.
const UPRIGHT: [&str; 3] = ["Hips", "Spine", "Head"];
/// The steps from the start to the hit.
const BEFORE_HIT: usize = 24;
/// The steps of the trace, five seconds after the hit.
const STEPS: usize = BEFORE_HIT + 300;
/// The strength, the largest lean with no hit in degrees, and the seconds after the hit from
/// which each upright part is within `BACK_DEGREES` of the run with no hit.
const GOALS: [(f32, f32, f32); 3] = [(0.25, 8.0, 1.1), (0.5, 4.0, 0.8), (1.0, 2.0, 0.6)];
const BACK_DEGREES: f32 = 1.5;
/// The largest turn of the struck arm at each strength of `GOALS`, in degrees.
const ARM_TURNS: [f32; 3] = [29.0, 20.8, 14.9];
/// The walk bobs the head about 2 degrees at each strength, also with a stiff drive.
const HEAD_HOLD_DEGREES: f32 = 2.5;

/// The world rotation of each part and the world position of the hips after each step from the
/// start of the ragdoll.
struct Trace {
    rotations: Vec<BTreeMap<&'static str, Quat>>,
    hips: Vec<Vec3>,
}

/// A walk with a powered ragdoll of `strength` from step 40, or with no ragdoll for `None`, and a
/// hit of 30 Ns on the left arm `BEFORE_HIT` steps later.
fn trace(strength: Option<f32>, hit: bool) -> Trace {
    let mut app = build();
    let id = named(&app, "Body").to_u64();
    command(
        &mut app,
        json!({ "type": "play_animation", "id": id, "clip": "Walk", "loop": true }),
    );
    step(&mut app, WALK_STEPS);
    if let Some(strength) = strength {
        command(
            &mut app,
            json!({ "type": "start_ragdoll", "id": id, "strength": strength }),
        );
    }
    let (mut rotations, mut hips) = (Vec::new(), Vec::new());
    for index in 0..STEPS {
        if hit && index == BEFORE_HIT {
            let arm = named(&app, "ArmLeft").to_u64();
            command(
                &mut app,
                json!({ "type": "apply_impulse", "id": arm, "impulse": [0, 0, 30] }),
            );
        }
        step(&mut app, 1);
        rotations.push(PARTS.map(|part| (part, rotation(&app, part))).into());
        hips.push(position(&app, "Hips"));
    }
    Trace { rotations, hips }
}

fn rotation(app: &App, part: &str) -> Quat {
    let transform = world_transform_3d(&app.world, named(app, part)).unwrap().0;
    transform.to_scale_rotation_translation().1
}

fn position(app: &App, part: &str) -> Vec3 {
    world_transform_3d(&app.world, named(app, part))
        .unwrap()
        .0
        .translation
        .into()
}

/// The angle in degrees between the up axis of a part and the world up axis.
fn lean(rotation: Quat) -> f32 {
    (rotation * Vec3::Y).angle_between(Vec3::Y).to_degrees()
}

/// The lean in degrees to the front, which is the direction of the hit.
fn forward_lean(rotation: Quat) -> f32 {
    let up = rotation * Vec3::Y;
    up.z.atan2(up.y).to_degrees()
}

/// How many times `differences` changes its sign, with no regard to the values near 0.
fn sign_changes(differences: impl Iterator<Item = f32>) -> usize {
    let signs: Vec<bool> = differences
        .filter(|difference| difference.abs() > BACK_DEGREES)
        .map(|difference| difference > 0.0)
        .collect();
    signs.windows(2).filter(|pair| pair[0] != pair[1]).count()
}

#[test]
fn a_powered_walk_at_full_strength_stays_on_its_clip() {
    let (powered, clip) = (trace(Some(1.0), false), trace(None, false));
    for index in 0..STEPS {
        for part in PARTS {
            let (found, wanted) = (powered.rotations[index][part], clip.rotations[index][part]);
            let turn = found.angle_between(wanted).to_degrees();
            // The keys of the walk are linear, so its turn speed changes in one step at each key.
            // At 4 Hz, the spring falls about 4 degrees behind such a corner.
            assert!(
                turn < 5.0,
                "step {index}: {part} is {turn} degrees from its clip"
            );
        }
        let gap = powered.hips[index].distance(clip.hips[index]);
        assert!(
            gap < 0.01,
            "step {index}: the hips are {gap} m from their clip"
        );
    }
}

#[test]
fn a_hit_on_a_powered_arm_leans_the_body_only_for_a_short_time() {
    let mut arm_turns = Vec::new();
    for (strength, hold, back) in GOALS {
        let (hit, plain) = (trace(Some(strength), true), trace(Some(strength), false));
        for part in UPRIGHT {
            let held = plain
                .rotations
                .iter()
                .map(|rotations| lean(rotations[part]))
                .fold(0.0, f32::max);
            let hold = if part == "Head" {
                hold.max(HEAD_HOLD_DEGREES)
            } else {
                hold
            };
            assert!(
                held < hold,
                "{strength}: {part} leans {held} degrees with no hit"
            );
            let difference = |index: usize| {
                let (found, wanted) = (hit.rotations[index][part], plain.rotations[index][part]);
                (found * Vec3::Y)
                    .angle_between(wanted * Vec3::Y)
                    .to_degrees()
            };
            let first = BEFORE_HIT + (back / DT) as usize;
            let late = (first..STEPS).map(difference).fold(0.0, f32::max);
            assert!(
                late < BACK_DEGREES,
                "{strength}: {part} leans {late} degrees away from the run with no hit after {back} s"
            );
            let changes = sign_changes((BEFORE_HIT..STEPS).map(|index| {
                forward_lean(hit.rotations[index][part])
                    - forward_lean(plain.rotations[index][part])
            }));
            assert!(
                changes <= 1,
                "{strength}: {part} swings through its pose {changes} times"
            );
        }
        let turn = (BEFORE_HIT..STEPS)
            .map(|index| {
                let (found, wanted) = (
                    hit.rotations[index]["ArmLeft"],
                    plain.rotations[index]["ArmLeft"],
                );
                found.angle_between(wanted).to_degrees()
            })
            .fold(0.0, f32::max);
        arm_turns.push(turn);
    }
    // The turns of section 7.3 of the HLDD, which a person found good to look at.
    for (turn, measured) in arm_turns.iter().zip(ARM_TURNS) {
        assert!(
            (turn - measured).abs() < 1.5,
            "the hit turns the arm {arm_turns:?} degrees, and not {ARM_TURNS:?}"
        );
    }
    assert!(
        arm_turns.windows(2).all(|pair| pair[0] > pair[1]),
        "a lower strength must let the hit turn the arm more, but it turns {arm_turns:?} degrees"
    );
}
