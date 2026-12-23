//! Runs 2D scene physics through the project loader without a window.

use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;
use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D, Vec2, World};
use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;
use serde_json::{json, Value};

const FIXED_DT: f32 = 1.0 / 60.0;

fn transform(position: [f32; 2], rotation: f32, scale: [f32; 2]) -> Value {
    json!({"position": position, "rotation": rotation, "scale": scale, "z": 3})
}

fn unit_square() -> Value {
    json!({"rectangle": {"half_extents": [0.5, 0.5]}})
}

fn floor() -> Value {
    json!({
        "name": "Floor",
        "transform2d": transform([0.0, -0.5], 0.0, [8.0, 1.0]),
        "collider2d": {"shape": unit_square()}
    })
}

/// A dynamic body that cannot turn, so its height at rest shows the size of its shape.
fn falling(position: [f32; 2], scale: [f32; 2], shape: Value) -> Value {
    json!({
        "name": "Falling",
        "transform2d": transform(position, 0.0, scale),
        "body": {"kind": "dynamic", "lock_rotation": true},
        "collider2d": {"shape": shape}
    })
}

fn load_project(entities: Value, settings: &str) -> Result<LoadedProject, ProjectError> {
    let script_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = \"Headless 2D physics\"\n{settings}"),
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            json!({"version": 7, "entities": entities}).to_string(),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(script_path),
    )
}

fn build_app(entities: Value, settings: &str) -> App {
    load_project(entities, settings)
        .unwrap()
        .build_app(true)
        .unwrap()
}

fn named(world: &World, name: &str) -> Entity {
    world
        .entities()
        .into_iter()
        .find(|&id| world.get_component::<Name>(id).is_some_and(|n| n.0 == name))
        .expect("scene has the named entity")
}

fn falling_transform(app: &App) -> Transform2D {
    let entity = named(&app.world, "Falling");
    *app.world.get_component::<Transform2D>(entity).unwrap()
}

#[test]
fn a_2d_box_falls_and_rests_on_a_floor_and_keeps_its_z_and_its_scale() {
    let rectangle = unit_square();
    let mut app = build_app(
        json!([floor(), falling([2.0, 4.0], [2.0, 1.0], rectangle)]),
        "",
    );

    app.step_frames(30, FIXED_DT);
    assert!(
        falling_transform(&app).position.y < 3.0,
        "the box must fall"
    );
    app.step_frames(210, FIXED_DT);

    let resting = falling_transform(&app);
    assert!(
        resting.position.abs_diff_eq(Vec2::new(2.0, 0.5), 0.02),
        "resting position {}",
        resting.position
    );
    assert_eq!(resting.z, 3.0);
    assert_eq!(resting.scale, Vec2::new(2.0, 1.0));
}

/// A sprite with an image goes from -1 to 1 at a scale of 1.
#[test]
fn a_default_collider_covers_a_sprite_with_an_image() {
    for (shape, case) in [
        (json!({}), "no shape"),
        (json!({"shape": {"rectangle": {}}}), "a rectangle"),
        (json!({"shape": {"circle": {}}}), "a circle"),
    ] {
        let entity = |name: &str, y: f32, kind: &str| {
            json!({
                "name": name,
                "transform2d": transform([0.0, y], 0.0, [1.0, 1.0]),
                "body": {"kind": kind, "lock_rotation": true},
                "collider2d": shape.clone()
            })
        };
        let entities = json!([
            entity("Fixed", 0.0, "static"),
            entity("Falling", 4.0, "dynamic")
        ]);
        let mut app = build_app(entities, "");
        app.step_frames(240, FIXED_DT);
        let distance = falling_transform(&app).position.y;
        assert!((distance - 2.0).abs() < 0.02, "{case}: {distance}");
    }
}

#[test]
fn each_shape_rests_at_the_height_that_its_scale_gives() {
    for (shape, scale, height) in [
        (unit_square(), [1.0, 3.0], 1.5),
        // The larger scale gives the radius of a circle.
        (json!({"circle": {"radius": 0.5}}), [2.0, 1.0], 1.0),
        (json!({"circle": {"radius": 0.5}}), [1.0, 3.0], 1.5),
        (
            json!({"capsule": {"radius": 0.25, "height": 1.0}}),
            [2.0, 3.0],
            1.5,
        ),
        // A capsule is never shorter than two radii.
        (
            json!({"capsule": {"radius": 0.25, "height": 1.0}}),
            [4.0, 1.0],
            1.0,
        ),
    ] {
        let case = format!("{shape} with the scale {scale:?}");
        let mut app = build_app(json!([floor(), falling([0.0, 3.0], scale, shape)]), "");
        app.step_frames(240, FIXED_DT);
        let y = falling_transform(&app).position.y;
        assert!((y - height).abs() < 0.02, "{case} rests at {y}");
    }
}

/// The polygon is a right triangle with its lowest edge at y = -0.5. A mirror also turns the order
/// of its points around.
#[test]
fn a_polygon_rests_on_a_floor_for_each_order_of_its_points() {
    let points = [[-0.5, -0.5], [1.0, -0.5], [-0.5, 0.5]];
    let mut clockwise = points;
    clockwise.reverse();
    for points in [points, clockwise] {
        for (scale, height) in [([1.0, 1.0], 0.5), ([2.0, 3.0], 1.5), ([-1.0, 1.0], 0.5)] {
            let polygon = json!({"polygon": {"points": points}});
            let mut app = build_app(json!([floor(), falling([0.0, 3.0], scale, polygon)]), "");
            app.step_frames(240, FIXED_DT);
            let y = falling_transform(&app).position.y;
            assert!(
                (y - height).abs() < 0.02,
                "{points:?} with the scale {scale:?} rests at {y}"
            );
        }
    }
}

/// The rectangle is 1 wide and 0.5 high, with its centre at 2 on its own x axis.
#[test]
fn a_rectangle_with_an_offset_is_at_the_correct_place() {
    let collider = json!({
        "shape": {"rectangle": {"half_extents": [0.5, 0.25]}},
        "offset": [2, 0]
    });
    let shelf = |angle: f32| {
        json!({
            "name": "Shelf",
            "transform2d": transform([0.0, 0.0], angle, [1.0, 1.0]),
            "collider2d": collider.clone()
        })
    };
    let mut turned_part = shelf(FRAC_PI_2);
    turned_part["name"] = json!("Part");
    let owner = json!({
        "name": "Owner",
        "transform2d": transform([0.0, 0.0], 0.0, [1.0, 1.0]),
        "body": {"kind": "static"},
        "children": [turned_part]
    });
    for (case, shelf, x, height) in [
        ("an angle of 0", shelf(0.0), 2.0, 0.75),
        ("an angle of 90 degrees", shelf(FRAC_PI_2), 0.0, 3.0),
        ("a turned part of a body", owner, 0.0, 3.0),
    ] {
        let ball = falling([x, 5.0], [1.0, 1.0], json!({"circle": {"radius": 0.5}}));
        let mut app = build_app(json!([shelf, ball]), "");
        app.step_frames(240, FIXED_DT);
        let y = falling_transform(&app).position.y;
        assert!((y - height).abs() < 0.02, "{case}: the ball rests at {y}");
    }
}

#[test]
fn a_body_in_which_no_collider_exists_falls_as_a_body_without_a_collider() {
    let polygon = json!({"polygon": {"points": [[-0.5, 0], [0.5, 0], [0, 1]]}});
    // The scale leaves the polygon no area.
    let with_collider = falling([0.0, 4.0], [1.0, 0.0], polygon);
    let mut without_collider = with_collider.clone();
    without_collider
        .as_object_mut()
        .unwrap()
        .remove("collider2d");
    let height = |body: Value| {
        let mut app = build_app(json!([body]), "");
        app.step_frames(30, FIXED_DT);
        falling_transform(&app).position.y
    };

    let expected = height(without_collider);
    assert!(
        expected < 3.0,
        "a body without a collider falls: {expected}"
    );
    assert_eq!(height(with_collider), expected);
}

#[test]
fn the_project_can_set_the_2d_gravity_on_each_axis() {
    let rectangle = unit_square();
    let settings = "[physics]\ngravity = [0.0, 50.0, 0.0]\ngravity_2d = [9.81, 0.0]\n";
    let mut app = build_app(
        json!([falling([0.0, 4.0], [1.0, 1.0], rectangle)]),
        settings,
    );
    app.step_frames(30, FIXED_DT);
    let position = falling_transform(&app).position;
    assert!(position.x > 1.0, "the box falls to the right: {position}");
    assert_eq!(position.y, 4.0);
}

#[test]
fn the_project_rejects_a_2d_gravity_that_is_not_finite() {
    let error = load_project(json!([]), "[physics]\ngravity_2d = [0.0, inf]\n")
        .expect_err("infinite gravity is invalid");
    assert!(
        error.to_string().contains("gravity must be finite"),
        "{error}"
    );
}
