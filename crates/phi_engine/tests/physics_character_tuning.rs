use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};

fn app(component: &str) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_character_tuning/scripts/index.ts");
    LoadedProject::from_sources(
        include_str!("fixtures/physics_character_tuning/phi.toml"),
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            include_str!("fixtures/physics_character_tuning/scenes/main.scn")
                .replace("StepProbe", component),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn result(app: &App, name: &str) -> Vec3 {
    let entity = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, n)| n.0 == name)
        .unwrap()
        .0;
    app.world
        .get_component::<Transform3D>(entity)
        .unwrap()
        .position
}

fn run(component: &str) -> App {
    let mut app = app(component);
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    app
}

#[test]
fn a_character_steps_up_03_but_not_05_or_a_step_above_its_limit() {
    let app = run("StepProbe");
    let low = result(&app, "Low result");
    let high = result(&app, "High result");
    let limited = result(&app, "Limited result");
    let width = result(&app, "Width result");
    let zero = result(&app, "Zero step result");
    assert!(
        low.x > 0.8 && (0.78..0.84).contains(&low.y) && low.z == 1.0,
        "low step: {low:?}"
    );
    assert!(high.x < 0.35 && high.y < 0.58, "high step: {high:?}");
    assert!(
        limited.x < 0.35 && limited.y < 0.58,
        "lower limit: {limited:?}"
    );
    assert!(
        width.x < 0.35 && width.y < 0.58,
        "not enough space: {width:?}"
    );
    assert!(zero.x < 0.35 && zero.y < 0.58, "disabled step: {zero:?}");
}

#[test]
fn a_character_stays_on_a_30_degree_slope_and_slides_on_a_60_degree_slope() {
    let app = run("SlopeProbe");
    let shallow = result(&app, "Shallow result");
    let steep = result(&app, "Steep result");
    let strict = result(&app, "Strict slope result");
    assert!(
        shallow.x.abs() < 0.1 && shallow.z == 1.0,
        "shallow: {shallow:?}"
    );
    assert!(steep.x < -0.2 && steep.z == 0.0, "steep: {steep:?}");
    assert!(
        strict.x < -0.2 && strict.z == 0.0,
        "stricter angle: {strict:?}"
    );
}

#[test]
fn a_character_snaps_down_a_small_ledge_but_not_during_a_jump() {
    let app = run("SnapProbe");
    let snap = result(&app, "Snap result");
    let jump = result(&app, "Jump result");
    let no_snap = result(&app, "No snap result");
    assert!(
        (snap.y - 0.51).abs() < 0.015 && snap.z == 1.0,
        "snap: {snap:?}"
    );
    assert!(jump.y > 0.7 && jump.z == 0.0, "jump: {jump:?}");
    assert!(
        (no_snap.y - 0.56).abs() < 0.015,
        "disabled snap: {no_snap:?}"
    );
}

#[test]
fn a_snap_landing_removes_downward_velocity() {
    let app = run("SnapProbe");
    let snap = result(&app, "Snap velocity");
    assert!((snap.y - 0.51).abs() < 0.015 && snap.z == 1.0, "{snap:?}");
    assert!(
        snap.x.abs() < 0.001,
        "downward velocity after snap: {snap:?}"
    );
    let prediction = result(&app, "No snap velocity");
    assert!((prediction.x + 0.5).abs() < 0.001, "{prediction:?}");
    assert!(
        (prediction.y - (0.55 - 0.5 / 60.0)).abs() < 0.001,
        "{prediction:?}"
    );
    assert_eq!(prediction.z, 1.0);
}

#[test]
fn a_jump_blocked_by_a_ceiling_does_not_snap_down() {
    let app = run("SnapProbe");
    let jump = result(&app, "Blocked jump result");
    assert!(jump.x > 0.25 && jump.y > 0.54, "blocked jump: {jump:?}");
}

#[test]
fn an_actual_floor_contact_precedes_a_predicted_flat_floor() {
    let app = run("ContactProbe");
    let normal = result(&app, "Seam normal");
    assert!((normal.x + 0.5).abs() < 0.02, "{normal:?}");
    assert!((normal.y - 0.866).abs() < 0.02, "{normal:?}");
}
