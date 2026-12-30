//! A 2D joint gives the same motion as a 3D joint of the same scene, also with a mirror. The axis of
//! a 3D hinge can turn around, and a 2D hinge has no axis.

use phi_core::{Entity, Transform2D, Transform3D, Vec2, Vec3, World};
use phi_scene::{load_scene_into_world, Joint, SceneDocument};
use serde_json::{json, Value};

use crate::{PhysicsSettings, PhysicsWorld2D, PhysicsWorld3D};

/// A turn of the panel in the file, in radians.
const TURN: f32 = 0.4;

struct Case {
    base_scale: [f32; 2],
    panel_scale: [f32; 2],
    gravity: Vec2,
}

fn base(dimension: &str, transform: Value, shape: Value, panel: Value) -> Value {
    json!({
        (format!("transform{dimension}")): transform,
        "body": { "kind": "kinematic" },
        (format!("collider{dimension}")): { "shape": shape },
        "children": [panel]
    })
}

fn scene(case: &Case, [joint_2d, joint_3d]: &[Value; 2]) -> Value {
    let [[bx, by], [px, py]] = [case.base_scale, case.panel_scale];
    let body = json!({ "kind": "dynamic", "linear_damping": 0.4, "angular_damping": 1.7 });
    let panel_2d = json!({
        "transform2d": { "position": [0.5, 0], "rotation": TURN, "scale": [px, py], "z": 0 },
        "body": body,
        "collider2d": { "shape": { "rectangle": { "half_extents": [0.4, 0.05] } } },
        "joint": joint_2d
    });
    let turn = phi_core::Quat::from_rotation_z(TURN);
    let panel_3d = json!({
        "transform3d": { "position": [0.5, 0, 0], "rotation": turn, "scale": [px, py, 1] },
        "body": body,
        "collider3d": { "shape": { "box": { "half_extents": [0.4, 0.05, 0.5] } } },
        "joint": joint_3d
    });
    let still = phi_core::Quat::IDENTITY;
    let base_2d = json!({ "position": [0, 0], "rotation": 0, "scale": [bx, by], "z": 0 });
    let base_3d = json!({ "position": [0, 0, 0], "rotation": still, "scale": [bx, by, 1] });
    let circle = json!({ "circle": { "radius": 0.05 } });
    let cube = json!({ "box": { "half_extents": [0.05, 0.05, 0.05] } });
    json!({ "version": 24, "entities": [
        base("2d", base_2d, circle, panel_2d), base("3d", base_3d, cube, panel_3d)
    ] })
}

/// The place and the angle of the 2D panel and of the 3D panel, in the space of the parent.
fn settle(case: &Case, joints: &[Value; 2]) -> [(Vec2, f32); 2] {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity: case.gravity.extend(0.0),
        gravity_2d: case.gravity,
        ..Default::default()
    });
    let file: SceneDocument = serde_json::from_value(scene(case, joints)).unwrap();
    load_scene_into_world(&mut world, &file).unwrap();
    let mut physics = (PhysicsWorld2D::default(), PhysicsWorld3D::default());
    for _ in 0..400 {
        physics.0.prepare_step(&mut world);
        physics.0.step(&mut world);
        physics.1.prepare_step(&mut world);
        physics.1.step(&mut world);
    }
    let panels: Vec<Entity> = world
        .query::<Joint>()
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let find = |is_2d: bool| {
        let has = |&&id: &&Entity| world.get_component::<Transform2D>(id).is_some() == is_2d;
        *panels.iter().find(has).unwrap()
    };
    let flat = world.get_component::<Transform2D>(find(true)).unwrap();
    let deep = world.get_component::<Transform3D>(find(false)).unwrap();
    let along = deep.rotation * Vec3::X;
    [
        (flat.position, Vec2::from_angle(flat.rotation).to_angle()),
        (deep.position.truncate(), along.y.atan2(along.x)),
    ]
}

fn assert_equal_in_2d_and_3d(joints: &[Value; 2]) -> Vec<f32> {
    let mut angles = Vec::new();
    let scales = [
        [1.0, 1.0],
        [-1.0, 1.0],
        [1.0, -1.0],
        [-1.0, -1.0],
        [-2.0, 2.0],
        [2.0, 0.5],
    ];
    for base_scale in scales {
        for panel_scale in scales {
            for gravity in [Vec2::NEG_Y * 9.81, Vec2::Y * 9.81] {
                let case = Case {
                    base_scale,
                    panel_scale,
                    gravity,
                };
                let [flat, deep] = settle(&case, joints);
                assert!(
                    flat.0.abs_diff_eq(deep.0, 0.02) && (flat.1 - deep.1).abs() < 0.02,
                    "{flat:?} in 2D is not {deep:?} in 3D, with the scales {base_scale:?} and \
                     {panel_scale:?} and the gravity {gravity}"
                );
                angles.push((flat.1 - TURN).to_degrees());
            }
        }
    }
    angles
}

#[test]
fn a_mirrored_hinge_has_the_same_limits_in_2d_and_3d() {
    let angles = assert_equal_in_2d_and_3d(&[
        json!({ "kind": "hinge", "anchor": [-0.5, 0], "limits_degrees": [-30, 10] }),
        json!({
            "kind": "hinge", "axis": [0, 0, 1], "anchor": [-0.5, 0, 0], "limits_degrees": [-30, 10]
        }),
    ]);
    for limit in [-30.0, -10.0, 10.0, 30.0] {
        let count = angles.iter().filter(|angle| (*angle - limit).abs() < 1.0);
        assert!(count.count() > 0, "no panel stops at {limit}: {angles:?}");
    }
}

/// The axis of a slider is a direction, so it does not take the side of a turn.
#[test]
fn a_mirrored_slider_has_the_same_limits_in_2d_and_3d() {
    assert_equal_in_2d_and_3d(&[
        json!({ "kind": "slider", "axis": [1, 2], "limits": [-0.3, 0.6] }),
        json!({ "kind": "slider", "axis": [1, 2, 0], "limits": [-0.3, 0.6] }),
    ]);
}
