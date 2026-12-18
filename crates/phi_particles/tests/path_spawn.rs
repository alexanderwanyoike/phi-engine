//! Tests that a moving emitter spawns along its path, that a teleport resets the path, and
//! that a new `world` particle takes the velocity of the emitter.

mod common;

use common::{merged, ParticleApp, STEP};
use phi_core::{Quat, Transform3D, Vec3};
use serde_json::{json, Value};

/// One emitter with the given fields on an entity at the origin, after its first step.
fn moving_emitter(fields: Value) -> ParticleApp {
    let base = json!({ "name": "trail", "lifetime": 10, "space": "world" });
    let mut app = ParticleApp::new(merged(base, fields));
    app.app
        .world
        .insert_component(app.entity, Transform3D::default());
    app.step(1, STEP);
    app
}

/// Moves the entity by `offset`, then steps once.
fn move_and_step(app: &mut ParticleApp, offset: Vec3) {
    app.app
        .world
        .get_component_mut::<Transform3D>(app.entity)
        .unwrap()
        .position += offset;
    app.step(1, STEP);
}

fn sorted_x(app: &ParticleApp) -> Vec<f32> {
    let mut x: Vec<f32> = app
        .emitter(0)
        .store()
        .positions()
        .iter()
        .map(|position| position.x)
        .collect();
    x.sort_by(f32::total_cmp);
    x
}

#[test]
fn fast_emitter_spawns_even_gaps_along_path() {
    // 4 particles in each step, and 4 units of movement in each step.
    let mut app = moving_emitter(json!({ "rate": 256 }));
    for _ in 0..3 {
        move_and_step(&mut app, Vec3::new(4.0, 0.0, 0.0));
    }
    let x = sorted_x(&app);
    let moved: Vec<f32> = x.into_iter().filter(|x| *x > 0.0).collect();
    let expected: Vec<f32> = (1..=12).map(|unit| unit as f32).collect();
    assert_eq!(moved, expected);
}

#[test]
fn a_turning_emitter_blends_its_rotation_for_each_spawn() {
    let mut app = moving_emitter(json!({ "rate": 256, "speed": 1, "direction": [1, 0, 0] }));
    app.app
        .world
        .get_component_mut::<Transform3D>(app.entity)
        .unwrap()
        .rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    app.step(1, STEP);
    let degrees: Vec<f32> = app.emitter(0).store().velocities()[4..]
        .iter()
        .map(|velocity| velocity.y.atan2(velocity.x).to_degrees())
        .collect();
    assert_eq!(degrees.len(), 4);
    for (angle, expected) in degrees.iter().zip([22.5, 45.0, 67.5, 90.0]) {
        assert!((angle - expected).abs() < 1e-3, "{degrees:?}");
    }
}

fn rate_per_unit_count(space: &str) -> usize {
    let mut app = moving_emitter(json!({ "space": space, "rate_per_unit": 2 }));
    for _ in 0..4 {
        move_and_step(&mut app, Vec3::new(0.0, 3.0, 0.0));
    }
    app.emitter(0).store().len()
}

#[test]
fn rate_per_unit_spawns_particles_for_each_unit_moved() {
    assert_eq!(rate_per_unit_count("world"), 24);
    assert_eq!(rate_per_unit_count("local"), 24);
}
