//! A 2D script character moves with `CharacterBody2D.moveAndSlide`.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform2D, Vec2};
use phi_engine::LoadedProject;
use phi_scene::{CharacterBody, MotionMode};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;
/// The center of the walker capsule is 0.6 above the floor, plus the safe margin.
const STANDING: f32 = 0.61;

fn app_from_scene(scene: &str) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_character_2d/scripts/index.ts");
    LoadedProject::from_sources(
        include_str!("fixtures/physics_character_2d/phi.toml"),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_owned())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

/// The probe scene with `component` on the player.
fn app(component: &str) -> App {
    app_from_scene(
        &include_str!("fixtures/physics_character_2d/scenes/main.scn")
            .replace("CharacterProbe", component),
    )
}

fn position(app: &App, name: &str) -> Vec2 {
    let id = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, n)| n.0 == name)
        .unwrap_or_else(|| panic!("no entity {name}"))
        .0;
    app.world.get_component::<Transform2D>(id).unwrap().position
}

fn first_error(app: &App) -> Option<String> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .first_error()
        .map(str::to_owned)
}

fn assert_runs(component: &str, frames: u32) -> App {
    let mut app = app(component);
    app.step_frames(frames, DT);
    assert_eq!(first_error(&app), None);
    app
}

fn assert_close(actual: Vec2, expected: Vec2, tolerance: f32) {
    assert!(
        (actual - expected).abs().max_element() < tolerance,
        "{actual:?} is not {expected:?}"
    );
}

#[test]
fn a_character_lands_slides_and_stops_at_the_ceiling_in_the_same_step() {
    let app = assert_runs("CharacterProbe", 1);
    assert_close(position(&app, "Landing"), Vec2::new(0.51, 2.49), 0.03);
    assert_close(position(&app, "Results"), Vec2::new(-2.0, 2.49), 0.03);
    assert_close(position(&app, "Player"), Vec2::new(-2.0, 2.49), 0.03);
}

#[test]
fn a_character_can_move_only_in_the_fixed_update_hook() {
    let app = assert_runs("CharacterPhaseProbe", 1);
    assert_eq!(position(&app, "Results"), Vec2::new(1.0, 1.0));
}

#[test]
fn a_character_spawned_in_the_phase_can_move_at_the_next_sync() {
    let app = assert_runs("NewCharacterProbe", 2);
    assert_close(position(&app, "New character"), Vec2::new(-4.0, 0.51), 0.03);
}

#[test]
fn a_destroyed_character_cannot_move() {
    assert_runs("DestroyedCharacterProbe", 1);
}

#[test]
fn the_physics_data_of_one_dimension_is_null_on_an_entity_of_the_other() {
    let app = assert_runs("DimensionProbe", 1);
    assert_eq!(position(&app, "Results"), Vec2::new(8.0, 8.0));
}

#[test]
fn a_failed_script_phase_does_not_move_the_character_in_physics() {
    let mut app = app("FailedPhaseProbe");
    app.step_frames(1, DT);
    let error = first_error(&app).expect("the fixed phase fails");
    assert!(error.contains("Expected failed phase."), "{error}");
    // The script keeps its new position, but the ray hits the top of the player at its start.
    assert_close(position(&app, "Results"), Vec2::new(0.51, 2.5), 0.02);
    // The update phase sends the kept position again, as for each change of a failed phase.
    assert_close(position(&app, "Player"), Vec2::new(0.0, 0.51), 0.02);
}

fn transform(position: [f32; 2], scale: [f32; 2]) -> Value {
    json!({"position": position, "rotation": 0, "scale": scale, "z": 0})
}

/// The default rectangle has half extents of 1, so the scale gives the half extents.
fn block(name: &str, position: [f32; 2], half_extents: [f32; 2]) -> Value {
    json!({"name": name, "transform2d": transform(position, half_extents), "collider2d": {}})
}

fn walker(walk: f32, position: [f32; 2], scale_x: f32, offset_x: f32) -> Value {
    json!({
        "name": "Player",
        "transform2d": transform(position, [scale_x, 1.0]),
        "character_body": {},
        "collider2d": {
            "shape": {"capsule": {"radius": 0.3, "height": 1.2}},
            "offset": [offset_x, 0]
        },
        "scripts": [{"component": "Walker", "props": {"walk": walk}}]
    })
}

fn path(scene: Value, steps: usize, names: &[&str]) -> Vec<Vec<Vec2>> {
    let mut app = app_from_scene(&scene.to_string());
    (0..steps)
        .map(|_| {
            app.step_frames(1, DT);
            assert_eq!(first_error(&app), None);
            names.iter().map(|name| position(&app, name)).collect()
        })
        .collect()
}

/// A low step on each side of the start, so each walker takes one step up.
fn steps_level(player: Value) -> Value {
    json!({"version": 7, "entities": [
        block("Floor", [0.0, -0.5], [12.0, 0.5]),
        block("Step right", [3.0, 0.1], [1.0, 0.1]),
        block("Step left", [-3.0, 0.1], [1.0, 0.1]),
        player
    ]})
}

#[test]
fn a_turned_character_that_walks_to_the_left_mirrors_the_walk_to_the_right() {
    let steps = 90;
    let right = path(
        steps_level(walker(3.0, [0.0, 1.0], 1.0, 0.3)),
        steps,
        &["Player"],
    );
    let left = path(
        steps_level(walker(-3.0, [0.0, 1.0], -1.0, 0.3)),
        steps,
        &["Player"],
    );
    for (step, (right, left)) in right.iter().zip(&left).enumerate() {
        let (right, left) = (right[0], left[0]);
        // The casts at the corner of a step can differ by a few millimetres between the two
        // sides, as in the mirror tests of phi_physics.
        assert_close(Vec2::new(-left.x, left.y), right, 0.01);
        assert!(right.x > -0.01, "step {step}: {right:?}");
    }
    let top = right.iter().map(|step| step[0].y).fold(f32::MIN, f32::max);
    assert!(
        top > 0.2 + STANDING - 0.02,
        "the walker takes the step: {top}"
    );
}

/// The rider adds gravity in each step, as the platformer of the HLDD does. Rapier moves a
/// character with a kinematic body only in a move that touches the body.
fn lift_level(speed: f32) -> Value {
    let mut lift = block("Lift", [0.0, -0.25], [2.0, 0.25]);
    lift["body"] = json!({"kind": "kinematic"});
    lift["scripts"] = json!([{"component": "Lift", "props": {"speed": speed}}]);
    let mut rider = walker(0.0, [0.0, 1.0], 1.0, 0.0);
    rider["scripts"] = json!([{"component": "Rider", "props": {}}]);
    json!({"version": 7, "entities": [lift, rider]})
}

#[test]
fn a_character_on_a_moving_platform_moves_with_it_in_both_directions() {
    for speed in [2.0, -2.0] {
        let path = path(lift_level(speed), 120, &["Player", "Lift"]);
        let landed = path
            .iter()
            .position(|step| (step[0].y - STANDING).abs() < 0.02)
            .expect("the character lands on the platform");
        let start = path[landed][0].x - path[landed][1].x;
        for (step, positions) in path.iter().enumerate().skip(landed + 1) {
            let [player, lift] = [positions[0], positions[1]];
            assert!(
                (player.x - lift.x - start).abs() < 0.02,
                "speed {speed}, step {step}: {player:?} on {lift:?}"
            );
            assert!((player.y - STANDING).abs() < 0.02, "{player:?}");
        }
        assert!(path[119][1].x * speed > 3.5, "{:?}", path[119]);
    }
}

/// A scene of version 24 with one character on a floor.
fn character_level(component: &str, character_body: Value) -> App {
    app_from_scene(
        &json!({"version": 24, "entities": [
            block("Floor", [0.0, -0.5], [12.0, 0.5]),
            {
                "name": "Player",
                "transform2d": transform([0.0, STANDING], [1.0, 1.0]),
                "character_body": character_body,
                "collider2d": {"shape": {"capsule": {"radius": 0.3, "height": 1.2}}},
                "scripts": [{"component": component}]
            }
        ]})
        .to_string(),
    )
}

fn character_body(app: &App) -> CharacterBody {
    let (id, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, n)| n.0 == "Player")
        .unwrap();
    *app.world.get_component::<CharacterBody>(id).unwrap()
}

#[test]
fn a_script_changes_a_character_to_floating_and_back() {
    let mut app = character_level("MotionModeSwitch", json!({}));
    app.step_frames(2, DT);
    assert_eq!(first_error(&app), None);
    assert_eq!(character_body(&app).motion_mode, MotionMode::Floating);
    app.step_frames(2, DT);
    assert_eq!(first_error(&app), None);
    assert_eq!(character_body(&app).motion_mode, MotionMode::Grounded);
}

#[test]
fn a_script_that_changes_the_floor_angle_keeps_the_motion_mode() {
    let mut app = character_level("FloorAngleEdit", json!({"motion_mode": "floating"}));
    app.step_frames(2, DT);
    assert_eq!(first_error(&app), None);
    let character = character_body(&app);
    assert_eq!(character.floor_max_angle, 0.5);
    assert_eq!(character.motion_mode, MotionMode::Floating);
}

#[test]
fn a_wrong_character_value_names_the_2d_class() {
    let mut app = character_level("CharacterChecks2D", json!({}));
    app.step_frames(1, DT);
    assert_eq!(first_error(&app), None);
}

#[test]
fn the_first_floating_move_clears_is_on_floor_and_hits_the_floor_as_a_wall() {
    let mut app = character_level("FloatingFloorProbe", json!({}));
    app.step_frames(1, DT);
    assert_eq!(first_error(&app), None);
}

fn floater(position: [f32; 2], down: f32) -> Value {
    let mut floater = walker(0.0, position, 1.0, 0.0);
    floater["character_body"] = json!({"motion_mode": "floating"});
    floater["scripts"] = json!([{"component": "Floater", "props": {"down": down}}]);
    floater
}

fn moving_block(name: &str, position: [f32; 2], half_extents: [f32; 2], speed: f32) -> Value {
    let mut block = block(name, position, half_extents);
    block["body"] = json!({"kind": "kinematic"});
    block["scripts"] = json!([{"component": "Lift", "props": {"speed": speed}}]);
    block
}

/// The floater moves down into the lift in each step, because Rapier moves a grounded character
/// with a kinematic body only in a move that touches the body.
#[test]
fn a_floating_character_does_not_move_with_a_platform_below_it() {
    let start = Vec2::new(0.0, STANDING);
    let scene = json!({"version": 24, "entities": [
        moving_block("Lift", [0.0, -0.25], [2.0, 0.25], 2.0),
        floater(start.to_array(), 1.0)
    ]});
    for (step, positions) in path(scene, 60, &["Player", "Lift"]).iter().enumerate() {
        assert_eq!(
            positions[0], start,
            "step {step}: the lift is at {:?}",
            positions[1]
        );
    }
}

#[test]
fn a_kinematic_body_pushes_a_floating_character_out_of_its_way() {
    let scene = json!({"version": 24, "entities": [
        moving_block("Pusher", [-2.0, 1.0], [0.5, 1.0], 2.0),
        floater([0.0, 1.0], 0.0)
    ]});
    let path = path(scene, 120, &["Player", "Pusher"]);
    let [player, pusher] = [path[119][0], path[119][1]];
    // The capsule has a radius of 0.3, and the pusher has a half width of 0.5.
    assert!(
        (player.x - pusher.x - 0.8).abs() < 0.05 && (player.y - 1.0).abs() < 1e-3,
        "the player is at {player:?} and the pusher at {pusher:?}"
    );
}
