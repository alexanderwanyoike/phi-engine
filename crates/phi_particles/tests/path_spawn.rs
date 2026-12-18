//! Tests that a moving emitter spawns along its path, that a teleport resets the path, and
//! that a new `world` particle takes the velocity of the emitter.

mod common;

use common::{merged, ParticleApp, STEP};
use phi_core::{Transform3D, Vec3};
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
