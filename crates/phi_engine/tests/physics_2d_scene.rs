//! Changes a running 2D scene: its entities, its poses, its layers and its pause.

use std::collections::BTreeMap;

use phi_core::{App, PauseReason, Stage, Time, Transform2D, Transform3D, Vec2};
use phi_scene::{load_scene_into_world, SceneDocument};
use serde_json::{json, Value};

#[path = "support/physics_2d_app.rs"]
mod physics_2d_app;

use physics_2d_app::{
    build_app, falling, falling_transform, floor, load_project, named, transform, unit_square,
    FIXED_DT,
};

fn box_above_a_floor() -> Value {
    json!([floor(), falling([2.0, 4.0], [1.0, 1.0], unit_square())])
}

fn position(app: &App) -> Vec2 {
    falling_transform(app).position
}

#[test]
fn a_removed_floor_stops_supporting_the_box() {
    let mut app = build_app(box_above_a_floor(), "");
    app.step_frames(180, FIXED_DT);
    assert!((position(&app).y - 0.5).abs() < 0.02, "the box rests");

    let floor = named(&app.world, "Floor");
    app.world.despawn(floor);
    assert_eq!(app.world.spawn().index, floor.index);
    app.step_frames(60, FIXED_DT);
    assert!(position(&app).y < -1.0, "the old collider must be gone");
}

#[test]
fn a_teleport_in_fixed_update_does_not_keep_the_old_velocity() {
    let mut app = build_app(box_above_a_floor(), "");
    let body = named(&app.world, "Falling");
    app.step_frames(30, FIXED_DT);
    app.add_system(Stage::FixedUpdate, move |world| {
        world
            .get_component_mut::<Transform2D>(body)
            .unwrap()
            .position
            .y = 10.0;
    });
    app.tick(FIXED_DT);

    let y = position(&app).y;
    assert!((9.99..10.0).contains(&y), "only one step of gravity: {y}");
}

#[test]
fn scene_load_restarts_the_same_fall() {
    let mut app = build_app(box_above_a_floor(), "");
    let old_body = named(&app.world, "Falling");
    app.step_frames(30, FIXED_DT);
    let first_fall = position(&app);
    assert!(first_fall.y < 3.0, "the first scene must step");
    app.step_frames(180, FIXED_DT);

    let scene: SceneDocument =
        serde_json::from_value(json!({"version": 7, "entities": box_above_a_floor()})).unwrap();
    load_scene_into_world(&mut app.world, &scene).unwrap();
    assert_ne!(named(&app.world, "Falling"), old_body);
    app.step_frames(30, FIXED_DT);
    assert_eq!(position(&app), first_fall);
}

#[test]
fn a_dynamic_box_from_a_prefab_lands_on_the_floor() {
    let root = falling([2.0, 4.0], [1.0, 1.0], unit_square());
    let mut app = load_project(
        json!([floor(), {"prefab": "prefabs/box.pfb"}]),
        "",
        BTreeMap::from([(
            "prefabs/box.pfb".to_owned(),
            json!({"version": 7, "root": root}).to_string(),
        )]),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    app.step_frames(210, FIXED_DT);
    assert!((position(&app).y - 0.5).abs() < 0.02, "{}", position(&app));
}

#[test]
fn collision_requires_both_masks_to_allow_the_other_layer() {
    for (mask, rests) in [(json!([]), false), (json!(["world"]), true)] {
        let mut entities = box_above_a_floor();
        entities[0]["collider2d"]["layers"] = json!(["world"]);
        entities[1]["collider2d"]["layers"] = json!(["props"]);
        entities[1]["collider2d"]["mask"] = mask.clone();
        let mut app = build_app(entities, "[physics]\nlayers = ['world', 'props']\n");
        app.step_frames(180, FIXED_DT);
        let y = position(&app).y;
        assert_eq!((y - 0.5).abs() < 0.02, rests, "the mask {mask}: {y}");
        assert_eq!(y < -2.0, !rests, "the mask {mask}: {y}");
    }
}

#[test]
fn a_paused_game_holds_a_falling_body_and_then_goes_on_with_the_same_fall() {
    let mut app = build_app(box_above_a_floor(), "");
    let mut without_pause = build_app(box_above_a_floor(), "");
    app.step_frames(20, FIXED_DT);
    let held = position(&app);
    assert!(held.y < 4.0, "the box falls");

    app.world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
    app.step_frames(30, FIXED_DT);
    assert_eq!(position(&app), held);

    app.world.resource_or_default::<Time>().paused = None;
    app.step_frames(20, FIXED_DT);
    without_pause.step_frames(40, FIXED_DT);
    assert_eq!(position(&app), position(&without_pause));
}

/// Each world has a box above a floor. The floors have different heights, so a box that rests on
/// the floor of the other world is at the wrong height.
#[test]
fn a_2d_body_and_a_3d_body_at_the_same_place_do_not_meet() {
    let entity = |name: &str, y: f32, size: f32| {
        json!({
            "name": name,
            "transform3d": {"position": [2, y, 0], "rotation": [0, 0, 0, 1], "scale": [size, 1, size]},
            "collider3d": {}
        })
    };
    let mut box_3d = entity("Box 3D", 4.0, 1.0);
    box_3d["body"] = json!({"kind": "dynamic"});
    let mut floor_2d = floor();
    floor_2d["transform2d"] = transform([0.0, 1.5], 0.0, [8.0, 1.0]);
    let mut app = build_app(
        json!([
            floor_2d,
            falling([2.0, 4.0], [1.0, 1.0], unit_square()),
            entity("Floor 3D", -0.5, 8.0),
            box_3d
        ]),
        "",
    );
    app.step_frames(240, FIXED_DT);

    let height_2d = position(&app).y;
    let height_3d = app
        .world
        .get_component::<Transform3D>(named(&app.world, "Box 3D"))
        .unwrap()
        .position
        .y;
    assert!((height_2d - 2.5).abs() < 0.02, "the 2D box: {height_2d}");
    assert!((height_3d - 0.5).abs() < 0.02, "the 3D box: {height_3d}");
}
