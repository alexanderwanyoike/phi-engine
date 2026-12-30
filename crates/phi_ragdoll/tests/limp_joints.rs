//! A start in the middle of a clip that turns a bone with no part gives the rig no new speed, and
//! the parts fall through the capsule of their character.

mod support;

use phi_core::Vec3;
use serde_json::json;
use support::figure_scene::{ball, hero, hinge, model, sphere, PARTS};
use support::probes::{probes, Snapshot};
use support::ragdoll_app::{app, start, Script, DT};

const START: u32 = 20;
const STEPS_AFTER: usize = 5;
const GRAVITY: f32 = 9.81;
/// The joint solver of Rapier pushes the parts back together with a small speed, so these margins
/// are for its corrections. A part with the speed of a bone with no part would be 0.5 m/s or more
/// faster.
const SOLVER_SPEED: f32 = 0.01;
const SOLVER_SPIN: f32 = 0.05;
/// In kg m/s, for the momentum of all parts.
const SOLVER_MOMENTUM: f32 = 0.01;

/// The kinetic energy and the linear momentum of the parts, with the Rapier velocities.
fn energy_and_momentum(snapshot: &Snapshot) -> (f32, Vec3) {
    PARTS
        .iter()
        .fold((0.0, Vec3::ZERO), |(energy, momentum), part| {
            let (radius, _, mass) = sphere(part);
            let (linear, angular) = (snapshot.linear[*part], snapshot.angular[*part]);
            let inertia = 0.4 * mass * radius * radius;
            let part_energy =
                0.5 * mass * linear.length_squared() + 0.5 * inertia * angular.length_squared();
            (energy + part_energy, momentum + linear * mass)
        })
}

fn largest(speeds: impl Iterator<Item = Vec3>) -> f32 {
    speeds.map(Vec3::length).fold(0.0, f32::max)
}

#[test]
fn a_bone_with_no_part_that_the_clip_turns_gives_the_parts_no_new_speed() {
    for joint in [ball, hinge] {
        let mut script = Script::default();
        script.fixed.insert(START, vec![start()]);
        let mut app = app(vec![model([0.0; 3], 1.0, joint())], script, "Sway", 0.0);
        app.step_frames(START + STEPS_AFTER as u32, DT);
        let probes = probes(&app);
        let clip = &probes.after_script[START as usize - 1];
        let (clip_linear, clip_angular) = (
            largest(clip.linear.values().copied()),
            largest(clip.angular.values().copied()),
        );
        let (clip_energy, clip_momentum) = energy_and_momentum(clip);
        let mass: f32 = PARTS.iter().map(|part| sphere(part).2).sum();
        for steps in 1..=STEPS_AFTER {
            let after = &probes.after_step[START as usize - 2 + steps];
            let fall = GRAVITY * DT * steps as f32;
            if steps == 1 {
                // In the step of the start, no part is faster than the clip and gravity made it.
                for part in PARTS {
                    let (clip, now) = (clip.linear[part].length(), after.linear[part].length());
                    assert!(
                        now <= clip + fall + SOLVER_SPEED,
                        "{part}: {now} m/s, the clip {clip}"
                    );
                }
            }
            let linear = largest(after.linear.values().copied());
            let angular = largest(after.angular.values().copied());
            assert!(
                linear <= clip_linear + fall + SOLVER_SPEED,
                "{steps}: {linear} m/s, the clip {clip_linear}"
            );
            assert!(
                angular <= clip_angular + SOLVER_SPIN,
                "{steps}: {angular} rad/s, the clip {clip_angular}"
            );
            let (energy, momentum) = energy_and_momentum(after);
            let gravity = Vec3::new(0.0, -mass * fall, 0.0);
            let error = momentum.distance(clip_momentum + gravity);
            assert!(
                error < SOLVER_MOMENTUM,
                "{steps}: the momentum {momentum} and not {}",
                clip_momentum + gravity
            );
            // Gravity can give at most this energy in the steps.
            let work = mass * fall * (clip_linear + fall);
            assert!(
                energy <= clip_energy + work,
                "{steps}: {energy} J, the clip {clip_energy} J"
            );
        }
    }
}

/// The side distance that the hips go in half a second of a fall in the place of `Hero`, with
/// the model below it or next to it.
fn side_push(below_hero: bool) -> f32 {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    let mut hero = hero([0.0, 1.01, 0.0], 1.0, ball());
    let mut entities = Vec::new();
    if !below_hero {
        let model = hero["children"].as_array_mut().unwrap().remove(0);
        let mut model = model;
        model["transform3d"]["position"] = json!([0.0, 0.01, 0.0]);
        entities.push(model);
    }
    entities.push(hero);
    let mut app = app(entities, script, "Walk", 0.0);
    app.step_frames(START, DT);
    app.step_frames(30, DT);
    let probes = probes(&app);
    let before = probes.after_script[START as usize - 1].bones["Hips"]
        .world
        .position;
    let after = probes.after_step.last().unwrap().bones["Hips"]
        .world
        .position;
    assert!(
        after.y < before.y - 1.0,
        "the hips fall from {before} to {after}"
    );
    Vec3::new(after.x - before.x, 0.0, after.z - before.z).length()
}

#[test]
fn the_hips_fall_through_the_place_of_the_capsule() {
    let below = side_push(true);
    assert!(
        below < 0.05,
        "the capsule pushes the hips {below} to the side"
    );
    // With no pair, the capsule pushes the hips out of it.
    let next_to = side_push(false);
    assert!(next_to > 0.2, "{next_to}");
}
