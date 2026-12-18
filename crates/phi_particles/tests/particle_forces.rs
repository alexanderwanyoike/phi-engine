//! Tests that gravity, drag, and radial and tangential acceleration move the particles by the
//! hand values. One particle spawns at time 0 and moves for the rest of its first step, so
//! after `n` steps it moved `n` times.

mod common;

use common::{ParticleApp, STEP};
use phi_core::Vec3;
use serde_json::{json, Value};

/// One particle that spawns in the first step, with the given emitter fields.
fn one_particle(fields: Value) -> ParticleApp {
    let mut emitter = json!({
        "name": "sparks", "lifetime": 10, "bursts": [{ "time": 0, "count": 1 }],
    });
    emitter
        .as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    ParticleApp::new(emitter)
}

fn motion(app: &ParticleApp) -> (Vec3, Vec3) {
    let store = app.emitter(0).store();
    assert_eq!(store.len(), 1);
    (store.positions()[0], store.velocities()[0])
}

#[test]
fn velocity_moves_a_particle_from_its_first_step() {
    let mut app = one_particle(json!({ "direction": [1, 0, 0], "speed": 2 }));
    app.step(4, STEP);
    assert_eq!(motion(&app), (Vec3::new(0.125, 0.0, 0.0), Vec3::X * 2.0));
}

#[test]
fn gravity_gives_the_hand_values() {
    // v_n = g n dt and p_n = g dt^2 n (n + 1) / 2, with n = 4 and dt = 1/64.
    let mut app = one_particle(json!({ "gravity": [0, -8, 0] }));
    app.step(4, STEP);
    assert_eq!(
        motion(&app),
        (
            Vec3::new(0.0, -80.0 / 4096.0, 0.0),
            Vec3::new(0.0, -0.5, 0.0)
        )
    );
}

#[test]
fn radial_acceleration_pushes_away_from_the_origin() {
    // The particle is at the origin in its first step, so the force starts in the second.
    // v_n = 1 + 2 (n - 1) dt and p_n = n dt + n (n - 1) dt^2.
    let mut app = one_particle(json!({
        "direction": [1, 0, 0], "speed": 1, "radial_acceleration": 2,
    }));
    app.step(4, STEP);
    assert_eq!(
        motion(&app),
        (
            Vec3::new(0.0625 + 12.0 / 4096.0, 0.0, 0.0),
            Vec3::new(1.09375, 0.0, 0.0)
        )
    );
}

#[test]
fn tangential_acceleration_turns_around_the_axis() {
    // In the second step the particle is at (dt, 0, 0), and Z x X is Y.
    let mut app = one_particle(json!({
        "direction": [1, 0, 0], "speed": 1, "tangential_acceleration": 2,
    }));
    app.step(2, STEP);
    assert_eq!(
        motion(&app),
        (
            Vec3::new(2.0 * STEP, 2.0 * STEP * STEP, 0.0),
            Vec3::new(1.0, 2.0 * STEP, 0.0)
        )
    );
}

#[test]
fn sparks_spiral_around_the_axis_with_no_gravity() {
    let mut app = one_particle(json!({
        "direction": [1, 0, 0], "speed": 1, "tangential_acceleration": 2,
    }));
    app.step(1, STEP);
    let mut turned = 0.0;
    let mut previous = motion(&app).0;
    for _ in 0..256 {
        app.step(1, STEP);
        let position = motion(&app).0;
        assert_eq!(position.z, 0.0);
        assert!(position.length() > previous.length(), "{position} goes in");
        turned += previous.truncate().angle_to(position.truncate());
        previous = position;
    }
    assert!(
        turned > std::f32::consts::FRAC_PI_2,
        "the spark turned {turned} radians"
    );
}

/// The velocity after one second with `drag`, at the given steps each second.
fn velocity_after_one_second_of_drag(steps: u32) -> Vec3 {
    let mut app = one_particle(json!({ "direction": [1, 0, 0], "speed": 4, "drag": 2 }));
    app.step(steps, 1.0 / steps as f32);
    motion(&app).1
}

#[test]
fn drag_gives_the_same_velocity_at_30_and_60_steps_each_second() {
    let at_30 = velocity_after_one_second_of_drag(30);
    let at_60 = velocity_after_one_second_of_drag(60);
    let exact = 4.0 * (-2.0_f64).exp() as f32;
    // Each step multiplies by expf(-drag * dt), which rounds by up to one unit in the last
    // place, so the steps differ by about 60 units in the last place (60 * 2^-24 = 3.6e-6).
    // The tolerance is 1e-5 of the speed.
    for velocity in [at_30, at_60] {
        assert!(
            (velocity.x - exact).abs() < 1e-5 * exact,
            "{velocity} and {exact}"
        );
        assert_eq!((velocity.y, velocity.z), (0.0, 0.0));
    }
    assert!(
        (at_30.x - at_60.x).abs() < 1e-5 * exact,
        "{at_30} and {at_60}"
    );
}
