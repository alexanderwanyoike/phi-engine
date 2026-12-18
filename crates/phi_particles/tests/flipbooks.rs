//! Tests that each particle shows the flipbook frame of its age.

mod common;

use common::{ParticleApp, STEP};
use phi_scene::ParticleDraws;
use serde_json::{json, Value};

/// An emitter of one particle with a life of 1 s and a flipbook of 4 by 2 frames.
fn flipbook(fields: Value) -> Value {
    common::merged(
        json!({
            "name": "smoke", "lifetime": 1, "bursts": [{ "time": 0, "count": 1 }],
            "image": "assets/images/smoke.png",
            "flipbook": { "columns": 4, "rows": 2 },
        }),
        fields,
    )
}

/// The frame and the age of the first particle.
fn frame_and_age(app: &ParticleApp) -> (f32, f32) {
    let draws = app.app.world.get_resource::<ParticleDraws>().unwrap();
    let age = app.emitter(0).store().ages()[0];
    (draws.instances[0].frame_u[0], age)
}

#[test]
fn flipbook_frame_follows_life_fraction() {
    let mut app = ParticleApp::new(flipbook(json!({})));
    let mut frames = Vec::new();
    for _ in 0..7 {
        app.step(8, STEP);
        let (frame, age) = frame_and_age(&app);
        assert_eq!(frame, (age * 8.0).floor(), "the frame at the age {age}");
        frames.push(frame);
    }
    assert_eq!(frames, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
}

/// The frames at the ages 0.125, 0.25 and so on to 0.875 s.
fn frames_each_eighth(app: &mut ParticleApp) -> Vec<f32> {
    (0..7)
        .map(|_| {
            app.step(8, STEP);
            frame_and_age(app).0
        })
        .collect()
}

#[test]
fn flipbook_frames_loop_at_fps() {
    let mut app = ParticleApp::new(flipbook(json!({
        "flipbook": { "columns": 4, "rows": 2, "fps": 16 },
    })));
    assert_eq!(
        frames_each_eighth(&mut app),
        [2.0, 4.0, 6.0, 0.0, 2.0, 4.0, 6.0]
    );
}

#[test]
fn flipbook_starts_at_start_frame_and_wraps() {
    let mut app = ParticleApp::new(flipbook(json!({
        "flipbook": { "columns": 4, "rows": 2, "start_frame": 3 },
    })));
    assert_eq!(
        frames_each_eighth(&mut app),
        [4.0, 5.0, 6.0, 7.0, 0.0, 1.0, 2.0]
    );
}
