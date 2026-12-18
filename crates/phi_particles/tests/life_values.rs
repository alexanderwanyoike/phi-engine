//! Tests that size, spin, colour and alpha follow their curves and gradients over the life of a
//! particle, in the instances of `ParticleDraws`.

mod common;

use common::{merged, ParticleApp, STEP};
use phi_scene::{ParticleDraws, ParticleInstance};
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
