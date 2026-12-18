//! Tests that size, spin, colour and alpha follow their curves and gradients over the life of a
//! particle, in the instances of `ParticleDraws`.

mod common;

use common::{merged, ParticleApp, STEP};
use phi_core::Color;
use phi_scene::{ParticleDraws, ParticleInstance, Particles};
use serde_json::{json, Value};

/// One particle with a lifetime of 1 s that spawns in the first step, so after `n` steps of
/// 1/64 s its life fraction is `n / 64`.
fn one_particle(fields: Value) -> ParticleApp {
    let base = json!({
        "name": "sparks", "lifetime": 1, "bursts": [{ "time": 0, "count": 1 }],
    });
    ParticleApp::new(merged(base, fields))
}

fn instance(app: &ParticleApp) -> ParticleInstance {
    let draws = app.app.world.get_resource::<ParticleDraws>().unwrap();
    assert_eq!(app.emitter(0).store().len(), 1);
    assert_eq!(draws.instances.len(), 1);
    draws.instances[0]
}

#[test]
fn size_curve_scales_particle_over_life() {
    let mut app = one_particle(json!({ "size": { "start": 2, "curve": [[0, 1], [1, 0]] } }));
    app.step(16, STEP);
    assert_eq!(instance(&app).position_size[3], 1.5);
    app.step(16, STEP);
    assert_eq!(instance(&app).position_size[3], 1.0);
}

#[test]
fn color_follows_its_gradient_and_alpha_curve() {
    let mut app = one_particle(json!({
        "color": [[0, [1, 0, 0, 1]], [1, [0, 0, 4, 1]]],
        "alpha": [[0, 1], [0.5, 0.5], [1, 0.5]],
    }));
    app.step(16, STEP);
    assert_eq!(instance(&app).color, [0.75, 0.0, 1.0, 0.75]);
    app.step(32, STEP);
    assert_eq!(instance(&app).color, [0.25, 0.0, 3.0, 0.5]);
}

#[test]
fn tint_multiplies_the_color() {
    let mut app = one_particle(json!({ "color": [0.5, 1, 1, 1] }));
    let entity = app.entity;
    app.app
        .world
        .get_component_mut::<Particles>(entity)
        .unwrap()
        .tint = Color::rgba(2.0, 0.5, 1.0, 0.25);
    app.step(1, STEP);
    assert_eq!(instance(&app).color, [1.0, 0.5, 1.0, 0.25]);
}

#[test]
fn rotation_starts_in_its_range() {
    let mut app = one_particle(json!({ "rotation_degrees": [90, 90] }));
    app.step(1, STEP);
    assert_eq!(instance(&app).axis_rotation[3], 90_f32.to_radians());
}

#[test]
fn spin_turns_a_particle_by_its_curve() {
    // The spin at step k is 64 (1 - k / 64) degrees each second, for 1/64 s. After 32 steps
    // the sum is 32 - 32 * 33 / 128 = 23.75 degrees.
    let mut app = one_particle(json!({
        "spin_degrees": { "start": 64, "curve": [[0, 1], [1, 0]] },
    }));
    app.step(32, STEP);
    assert_eq!(instance(&app).axis_rotation[3], 23.75_f32.to_radians());
}
