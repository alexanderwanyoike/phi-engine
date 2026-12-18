//! Tests that each particle takes its random values from its own seed.

mod common;

use common::{ParticleApp, STEP};
use serde_json::{json, Value};

fn emitter(rate: u32) -> Value {
    json!({ "name": "sparks", "lifetime": [1, 4], "rate": rate })
}

fn lifetime_bits(app: &ParticleApp) -> Vec<(u32, u32)> {
    let store = app.emitter(0).store();
    store
        .seeds()
        .iter()
        .zip(store.lifetimes())
        .map(|(seed, lifetime)| (*seed, lifetime.to_bits()))
        .collect()
}

#[test]
fn the_same_seed_and_steps_give_the_same_bits() {
    let mut first = ParticleApp::new(emitter(64));
    let mut second = ParticleApp::new(emitter(64));
    first.step(40, STEP);
    second.step(40, STEP);
    assert_eq!(lifetime_bits(&first), lifetime_bits(&second));
    assert_eq!(first.emitter(0).store(), second.emitter(0).store());
}

#[test]
fn another_seed_gives_other_values() {
    let mut first = ParticleApp::with_emitters(&[emitter(64)], Some(7));
    let mut second = ParticleApp::with_emitters(&[emitter(64)], Some(8));
    first.step(8, STEP);
    second.step(8, STEP);
    assert_ne!(lifetime_bits(&first), lifetime_bits(&second));
}

#[test]
fn a_change_of_rate_does_not_change_the_other_particles() {
    let mut slow = ParticleApp::new(emitter(64));
    let mut fast = ParticleApp::new(emitter(128));
    slow.step(8, STEP);
    fast.step(8, STEP);
    let fast = lifetime_bits(&fast);
    let slow = lifetime_bits(&slow);
    assert_eq!(slow.len(), 8);
    assert_eq!(slow[..], fast[..8]);
}

#[test]
fn each_emitter_of_an_effect_has_its_own_values() {
    let mut app = ParticleApp::with_emitters(
        &[
            emitter(64),
            json!({ "name": "smoke", "lifetime": [1, 4], "rate": 64 }),
        ],
        Some(7),
    );
    app.step(4, STEP);
    assert_ne!(
        app.emitter(0).store().seeds(),
        app.emitter(1).store().seeds()
    );
}
