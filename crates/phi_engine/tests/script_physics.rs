use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Quat, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_scene::world_transform_3d;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;

fn scene(script: Option<&str>, tilted: bool) -> Value {
    let scripts = if let Some(component) = script {
        json!([{"component": component, "props": {}}])
    } else {
        json!([])
    };
    let rotation = if tilted {
        [0.1, 0.2, 0.3, 0.9]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    };
    json!({
        "version": 7,
        "entities": [
            {
                "name": "Floor",
                "transform3d": {"position": [0, -0.5, 0], "rotation": [0, 0, 0, 1], "scale": [8, 1, 8]},
                "collider3d": {}
            },
            {
                "name": "Crate",
                "transform3d": {"position": [2, 4, 0], "rotation": rotation, "scale": [1, 1, 1]},
                "body": {"kind": "dynamic"},
                "collider3d": {},
                "mesh3d": {
                    "shape": "cube",
                    "material": {
                        "albedo": {"r": 0.25, "g": 0.36, "b": 0.43, "a": 1.0},
                        "metallic": 0.15,
                        "roughness": 0.5,
                        "emissive": {"r": 0, "g": 0, "b": 0, "a": 1},
                        "emissive_strength": 0
                    },
                    "visible": true
                },
                "scripts": scripts
            },
            {
                "name": "Witness",
                "transform3d": {"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]}
            }
        ]
    })
}

fn build_app(with_script: bool) -> App {
    build_app_with_script(with_script.then_some("PhysicsPoseProbe"), false)
}

fn build_app_with_script(script: Option<&str>, tilted: bool) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_physics/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Script physics poses'\n",
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            scene(script, tilted).to_string(),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn transform(app: &App, name: &str) -> Transform3D {
    let (entity, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap();
    *app.world.get_component::<Transform3D>(entity).unwrap()
}

fn position(app: &App, name: &str) -> Vec3 {
    transform(app, name).position
}

#[test]
fn scripts_read_the_physics_pose_in_fixed_update_and_update() {
    let mut app = build_app(true);
    app.step_frames(30, DT);

    let crate_position = position(&app, "Crate");
    let witness = position(&app, "Witness");
    assert!(
        crate_position.y < 3.0,
        "a colour edit must not stop the fall"
    );
    assert_eq!(
        witness.x, crate_position.y,
        "onUpdate reads the just-completed physics step"
    );
    assert!(
        witness.y > crate_position.y && witness.y < 4.0,
        "onFixedUpdate reads the previous step"
    );
}

#[test]
fn colour_edits_keep_the_same_physics_trajectory() {
    let mut scripted = build_app(true);
    let mut control = build_app(false);
    scripted.step_frames(30, DT);
    control.step_frames(30, DT);
    assert_eq!(position(&scripted, "Crate"), position(&control, "Crate"));
}

#[test]
fn colour_edits_keep_the_rotating_trajectory_equal() {
    let mut scripted = build_app_with_script(Some("PhysicsPoseProbe"), true);
    let mut control = build_app_with_script(None, true);
    for _ in 0..120 {
        scripted.step_frames(1, DT);
        control.step_frames(1, DT);
        assert_eq!(transform(&scripted, "Crate"), transform(&control, "Crate"));
    }
    assert!(transform(&scripted, "Crate").position.y < 1.0);
}

#[test]
fn a_script_impulse_in_update_moves_a_crate_on_the_next_fixed_step() {
    let mut app = build_app_with_script(Some("ImpulseProbe"), false);
    app.step_frames(1, DT);
    assert_eq!(position(&app, "Crate").x, 2.0);
    app.step_frames(1, DT);
    assert!(
        position(&app, "Crate").x > 2.02,
        "the queued impulse must move the crate"
    );
    assert!(
        position(&app, "Witness").z > 2.0,
        "the script reads the resulting velocity"
    );
}

#[test]
fn an_impulse_at_the_point_of_a_ray_hit_also_turns_a_crate() {
    let mut app = build_app_with_script(Some("ImpulseAtPoint"), false);
    app.step_frames(1, DT);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    let pose = transform(&app, "Crate");
    let moved = pose.position.x - 2.0;
    assert!((moved - 3.0 * DT).abs() < 1e-4, "{moved}");
    // The crate is 1 unit wide and has a mass of 1, so its inertia is 1/6. The spin is
    // -0.25 * 3 / (1/6) = -4.5 radians each second around z.
    let expected = Quat::from_rotation_z(-4.5 * DT);
    let rotation = pose.rotation;
    assert!(rotation.abs_diff_eq(expected, 1e-4), "{rotation}");
}

#[test]
fn first_fixed_colour_edit_keeps_the_exact_initial_quaternion() {
    let mut scripted = build_app(true);
    let mut control = build_app(false);
    let component = std::f32::consts::FRAC_1_SQRT_2.next_down();
    let rotation = Quat::from_xyzw(component, 0.0, 0.0, component);
    assert!(rotation.is_normalized());
    for app in [&mut scripted, &mut control] {
        let entity = app
            .world
            .query::<Name>()
            .into_iter()
            .find(|(_, name)| name.0 == "Crate")
            .unwrap()
            .0;
        app.world
            .get_component_mut::<Transform3D>(entity)
            .unwrap()
            .rotation = rotation;
    }
    scripted.step_frames(1, DT);
    control.step_frames(1, DT);
    assert_eq!(
        transform(&scripted, "Crate"),
        transform(&control, "Crate"),
        "an edit before the first simulated pose must preserve the quaternion"
    );
}

#[test]
fn impulse_uses_the_mass_of_a_new_colliderless_body() {
    let mut app = build_app_with_script(Some("MassImpulseProbe"), false);
    app.step_frames(1, DT);
    assert!(
        (position(&app, "Colliderless").x - 10.05).abs() < 0.001,
        "an impulse on a new colliderless body must use its unit mass"
    );
}

#[test]
fn impulse_uses_a_collider_mass_changed_in_the_same_phase() {
    let mut app = build_app_with_script(Some("MassImpulseProbe"), false);
    app.step_frames(1, DT);
    let expected = 2.0 + 2.0 * DT;
    assert!(
        (position(&app, "Crate").x - expected).abs() < 0.001,
        "an impulse must use the changed density of the crate"
    );
}

#[test]
fn a_rejected_physics_spawn_is_removed_from_the_script_scene() {
    let mut app = build_app_with_script(Some("RejectedPhysicsSpawn"), false);
    app.step_frames(2, DT);
    assert!(!app
        .world
        .query::<Name>()
        .into_iter()
        .any(|(_, name)| name.0 == "Rejected" || name.0 == "RejectedChild"));
    let witness = position(&app, "Witness");
    assert_eq!(
        witness.z, 1.0,
        "the script continues after the rejected command"
    );
    assert_eq!(
        [witness.x, witness.y],
        [0.0, 0.0],
        "a rejected spawn and the child that Rust then refuses must not remain live in the script scene"
    );
}

#[test]
fn invalid_physics_values_are_refused_at_the_script_call() {
    let mut app = build_app_with_script(Some("PhysicsValidationProbe"), false);
    app.step_frames(1, DT);
    let witness = position(&app, "Witness");
    assert_eq!(
        witness.x, 15.0,
        "each invalid physics input reports its field, value and example"
    );
    assert_eq!(witness.y, 1.0, "invalid assignments keep the old settings");
    assert_eq!(
        witness.z, 1.0,
        "an invalid blueprint does not enter the script scene"
    );
}

#[test]
fn impulses_to_a_body_removed_or_made_static_in_the_same_phase_are_cancelled() {
    let mut app = build_app_with_script(Some("ImpulseCancellationProbe"), false);
    app.step_frames(2, DT);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(position(&app, "Crate").x, 2.0);
    assert!(!app
        .world
        .query::<Name>()
        .iter()
        .any(|(_, name)| name.0 == "Cancelled"));
}

#[test]
fn collider_shapes_and_offsets_are_read_only_values() {
    let mut app = build_app_with_script(Some("FrozenPhysicsProbe"), false);
    app.step_frames(1, DT);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(position(&app, "Witness"), Vec3::new(3.0, 1.0, 1.0));
}

/// The script changes the parent and the kind of the box in one `onFixedUpdate`.
#[test]
fn a_thrown_box_flies_on_with_the_speed_of_the_hand() {
    let mut app = build_app_with_script(Some("ThrowProbe"), false);
    let mut places = Vec::new();
    for _ in 0..20 {
        app.step_frames(1, DT);
        let names = app.world.query::<Name>();
        let (entity, _) = names.into_iter().find(|(_, name)| name.0 == "Box").unwrap();
        places.push(
            world_transform_3d(&app.world, entity)
                .unwrap()
                .0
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
fn a_box_that_a_script_teleports_and_releases_in_one_step_stays_at_the_new_place() {
    let mut app = build_app_with_script(Some("TeleportThrowProbe"), false);
    app.step_frames(20, DT);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    // The hand made 4 steps to the right before it let the box go.
    let expected = Vec3::new(1.0 + 4.0 * 3.0 * DT, 40.0, 0.0);
    let found = position(&app, "Box");
    assert!(found.abs_diff_eq(expected, 1e-4), "{found}");
}
