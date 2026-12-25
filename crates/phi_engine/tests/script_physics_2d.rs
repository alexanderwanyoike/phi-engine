//! Runs scripts on 2D bodies through the project loader without a window.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform2D, Vec2};
use phi_engine::LoadedProject;
use phi_scene::{world_transform_2d, BodyPoses2D};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;

fn transform(position: [f32; 2], rotation: f32) -> Value {
    json!({"position": position, "rotation": rotation, "scale": [1, 1], "z": 0})
}

/// A turned crate above a floor, so its first contact turns it.
fn build_app(script: Option<&str>) -> App {
    let scripts: Vec<_> = script
        .iter()
        .map(|component| json!({"component": component, "props": {}}))
        .collect();
    let entities = json!([
        {
            "name": "Floor",
            "transform2d": transform([0.0, -1.0], 0.0),
            "collider2d": {"shape": {"rectangle": {"half_extents": [8, 1]}}}
        },
        {
            "name": "Crate",
            "transform2d": transform([0.0, 3.0], 0.4),
            "body": {"kind": "dynamic"},
            "collider2d": {"shape": {"rectangle": {"half_extents": [0.5, 0.5]}}},
            "sprite2d": {
                "color": {"r": 1, "g": 1, "b": 1, "a": 1},
                "emissive": 0,
                "shape": "quad",
                "visible": true
            },
            "scripts": scripts
        },
        {"name": "Report", "transform2d": transform([0.0, 0.0], 0.0)}
    ]);
    LoadedProject::from_sources(
        "[project]\nname = 'Scripts on 2D bodies'\n",
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            json!({"version": 7, "entities": entities}).to_string(),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/script_physics_2d/scripts/index.ts"),
        ),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn read(app: &App, name: &str) -> Transform2D {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    let names = app.world.query::<Name>();
    let (entity, _) = names
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap();
    *app.world.get_component::<Transform2D>(entity).unwrap()
}

#[test]
fn a_script_reads_the_velocities_of_a_2d_body() {
    let mut app = build_app(Some("VelocityReporter"));
    app.step_frames(10, DT);
    let falling = read(&app, "Report");
    assert!(
        falling
            .position
            .abs_diff_eq(Vec2::new(0.0, -9.81 * 10.0 * DT), 0.01),
        "the velocity of a fall of 10 steps: {}",
        falling.position
    );

    let mut turned = false;
    for step in 0..90 {
        app.step_frames(1, DT);
        let report = read(&app, "Report");
        let pose = app.world.get_resource::<BodyPoses2D>().unwrap().0[0];
        assert_eq!(report.position, pose.linear_velocity, "step {step}");
        assert_eq!(report.rotation, pose.angular_velocity, "step {step}");
        turned |= pose.angular_velocity.abs() > 1.0;
    }
    assert!(turned, "the contact must turn the crate");
}

#[test]
fn a_script_change_to_a_sprite_does_not_move_its_2d_body() {
    let mut scripted = build_app(Some("PoseReporter"));
    let mut control = build_app(None);
    for step in 0..120 {
        scripted.step_frames(1, DT);
        control.step_frames(1, DT);
        let body = read(&scripted, "Crate");
        assert_eq!(
            body.position,
            read(&control, "Crate").position,
            "step {step}"
        );
        assert_eq!(
            body.rotation,
            read(&control, "Crate").rotation,
            "step {step}"
        );
        let report = read(&scripted, "Report");
        assert_eq!(report.position, body.position, "step {step}");
        assert_eq!(report.rotation, body.rotation, "step {step}");
    }
}

#[test]
fn a_script_impulse_moves_a_2d_body_by_its_mass() {
    let mut app = build_app(Some("ImpulseByMass"));
    app.step_frames(1, DT);
    let light = read(&app, "Light").position.x - 10.0;
    assert!((light - 3.0 * DT).abs() < 1e-4, "a mass of 1: {light}");
    let heavy = read(&app, "Crate").position.x;
    assert!((heavy - 2.0 * DT).abs() < 1e-4, "a mass of 2: {heavy}");
}

#[test]
fn an_impulse_at_the_point_of_a_ray_hit_also_turns_a_2d_body() {
    let mut app = build_app(Some("ImpulseAtPoint"));
    app.step_frames(1, DT);
    let pose = read(&app, "Crate");
    assert!(
        (pose.position.x - 3.0 * DT).abs() < 1e-4,
        "{}",
        pose.position
    );
    // The crate is 1 unit wide and has a mass of 1, so its inertia is 1/6. The spin is
    // -0.25 * 3 / (1/6) = -4.5 radians each second.
    let turned = pose.rotation - 0.4;
    assert!((turned + 4.5 * DT).abs() < 1e-4, "{turned}");
}

#[test]
fn an_impulse_has_no_effect_on_a_2d_body_that_the_same_phase_stops_or_removes() {
    let mut app = build_app(Some("CancelledImpulses"));
    app.step_frames(3, DT);
    assert_eq!(read(&app, "Crate").position, Vec2::new(0.0, 3.0));
}

#[test]
fn a_wrong_impulse_gives_an_error_at_the_call_that_names_the_correct_service() {
    let mut app = build_app(Some("ImpulseErrors"));
    app.step_frames(1, DT);
    assert_eq!(read(&app, "Crate").z, 1.0, "the script made all its checks");
}

#[test]
fn an_impulse_on_an_entity_that_leaves_at_the_end_of_the_phase_gives_no_error() {
    let mut app = build_app(Some("ImpulseBeforeLateRemoval"));
    app.step_frames(1, DT);
    assert_eq!(read(&app, "Crate").z, 1.0);
}

/// The script changes the parent and the kind of the box in one `onFixedUpdate`.
#[test]
fn a_thrown_2d_box_flies_on_with_the_speed_of_the_hand() {
    let mut app = build_app(Some("ThrowProbe"));
    let mut places = Vec::new();
    for _ in 0..20 {
        app.step_frames(1, DT);
        let names = app.world.query::<Name>();
        let (entity, _) = names.into_iter().find(|(_, name)| name.0 == "Box").unwrap();
        places.push(
            world_transform_2d(&app.world, entity)
                .unwrap()
                .affine
                .translation
                .x,
        );
    }
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);

    let steps: Vec<f32> = places.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let one_step = 3.0 * DT;
    for (index, step) in steps.iter().enumerate() {
        // In the step of the throw, the hand moves the box and then the physics does.
        let expected = if index == 2 { 2.0 * one_step } else { one_step };
        assert!((step - expected).abs() < 1e-4, "{index}: {steps:?}");
    }
}

#[test]
fn a_2d_box_that_a_script_teleports_and_releases_in_one_step_stays_at_the_new_place() {
    let mut app = build_app(Some("TeleportThrowProbe"));
    app.step_frames(20, DT);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    // The hand made 4 steps to the right before it let the box go.
    let expected = Vec2::new(1.0 + 4.0 * 3.0 * DT, 40.0);
    let found = read(&app, "Box").position;
    assert!(found.abs_diff_eq(expected, 1e-4), "{found}");
}
