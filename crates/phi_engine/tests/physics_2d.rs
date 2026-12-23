//! Runs 2D scene physics through the project loader without a window.

use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;

use phi_core::{Transform2D, Vec2};
use serde_json::{json, Value};

#[path = "support/physics_2d_app.rs"]
mod physics_2d_app;

use physics_2d_app::{
    build_app, falling, falling_transform, floor, load_project, transform, unit_square, FIXED_DT,
};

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
/// of its points around. The body can turn, so a wrong edge below it tips it over.
#[test]
fn a_polygon_rests_level_on_a_floor_for_each_order_of_its_points() {
    let points = [[-0.5, -0.5], [1.0, -0.5], [-0.5, 0.5]];
    let mut clockwise = points;
    clockwise.reverse();
    for points in [points, clockwise] {
        for (scale, height) in [([1.0, 1.0], 0.5), ([2.0, 3.0], 1.5), ([-1.0, 1.0], 0.5)] {
            assert_rests_level(&points, scale, height);
        }
    }
}

/// The lowest edge has a point at x = -0.5, and the centre of mass is at x = 0.
#[test]
fn a_polygon_with_a_point_on_a_straight_edge_rests_level() {
    let points = [
        [-1.0, -0.5],
        [-0.5, -0.5],
        [1.0, -0.5],
        [1.0, 0.5],
        [-1.0, 0.5],
    ];
    assert_rests_level(&points, [1.0, 1.0], 0.5);
}

fn assert_rests_level(points: &[[f32; 2]], scale: [f32; 2], height: f32) {
    let mut body = falling([0.0, 3.0], scale, json!({"polygon": {"points": points}}));
    body["body"]["lock_rotation"] = json!(false);
    let mut app = build_app(json!([floor(), body]), "");
    app.step_frames(240, FIXED_DT);
    let Transform2D {
        position, rotation, ..
    } = falling_transform(&app);
    assert!(
        (position.y - height).abs() < 0.02 && rotation.abs() < 0.02,
        "{points:?} with the scale {scale:?} rests at {} with the angle {rotation}",
        position.y
    );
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
    let error = load_project(
        json!([]),
        "[physics]\ngravity_2d = [0.0, inf]\n",
        BTreeMap::new(),
    )
    .expect_err("infinite gravity is invalid");
    assert!(
        error.to_string().contains("gravity must be finite"),
        "{error}"
    );
}
