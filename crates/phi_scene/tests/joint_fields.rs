//! The `joint` field of an entity joins its body to the nearest body above it.

use std::collections::BTreeMap;

use phi_core::World;
use phi_scene::{load_scene_into_world, PrefabDocument, PrefabLibrary, SceneDocument};
use serde_json::{json, Value};

const PREFAB: &str = "prefabs/panel.pfb";

fn transform_2d() -> Value {
    json!({ "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 })
}

fn transform_3d() -> Value {
    json!({ "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] })
}

fn panel_3d(joint: Value) -> Value {
    json!({ "transform3d": transform_3d(), "body": { "kind": "dynamic" }, "joint": joint })
}

fn arm_2d(joint: Value) -> Value {
    json!({ "transform2d": transform_2d(), "body": { "kind": "dynamic" }, "joint": joint })
}

fn drone(children: Value) -> Value {
    json!({ "transform3d": transform_3d(), "body": {}, "children": children })
}

fn torso(children: Value) -> Value {
    json!({ "transform2d": transform_2d(), "body": {}, "children": children })
}

fn hinge() -> Value {
    json!({ "kind": "hinge", "axis": [0, 0, 1] })
}

fn load_with(entities: Value, prefab_root: Value) -> Result<(), String> {
    let prefab = json!({ "version": 24, "root": prefab_root });
    let prefab =
        serde_json::from_value::<PrefabDocument>(prefab).map_err(|error| error.to_string())?;
    let mut world = World::new();
    let prefabs = BTreeMap::from([(PREFAB.to_owned(), prefab)]);
    world.insert_resource(PrefabLibrary::new(prefabs).unwrap());
    let scene = json!({ "version": 24, "entities": entities });
    let scene = serde_json::from_value::<SceneDocument>(scene).map_err(|e| e.to_string())?;
    load_scene_into_world(&mut world, &scene)
        .map(drop)
        .map_err(|error| error.to_string())
}

fn load(entities: Value) -> Result<(), String> {
    load_with(entities, json!({}))
}

#[track_caller]
fn assert_refused(entities: Value, expected: &str) {
    assert_eq!(load(entities), Err(expected.to_owned()));
}

/// The error of the joint of a 3D panel on a drone, or of a 2D arm on a torso.
#[track_caller]
fn assert_joint_refused(in_3d: bool, joint: Value, expected: &str) {
    let entity = if in_3d {
        drone(json!([panel_3d(joint)]))
    } else {
        torso(json!([arm_2d(joint)]))
    };
    let expected = format!("entities[0].children[0].joint{expected}");
    assert_refused(json!([entity]), &expected);
}

#[test]
fn each_kind_loads_with_all_its_fields() {
    for joint in [
        json!({ "kind": "fixed", "enabled": false, "anchor": [-0.3, 0, 0] }),
        json!({ "kind": "hinge", "axis": [0, 0, 1], "limits_degrees": [-80, 10] }),
        json!({ "kind": "ball", "axis": [1, 0, 0], "swing_degrees": 45, "twist_degrees": [-20, 20] }),
        json!({ "kind": "ball" }),
        json!({ "kind": "slider", "axis": [0, 2, 0], "limits": [0, 1.5] }),
    ] {
        assert_eq!(load(json!([drone(json!([panel_3d(joint)]))])), Ok(()));
    }
    for joint in [
        json!({ "kind": "fixed", "anchor": [0.1, 0.2] }),
        json!({ "kind": "hinge", "limits_degrees": [-150, 60] }),
        json!({ "kind": "slider", "axis": [1, 0], "limits": [0, 1.5] }),
    ] {
        assert_eq!(load(json!([torso(json!([arm_2d(joint)]))])), Ok(()));
    }
}

#[test]
fn a_joint_needs_a_body_on_its_entity() {
    let entity = json!({ "transform3d": transform_3d(), "joint": hinge() });
    assert_refused(
        json!([drone(json!([entity]))]),
        "entities[0].children[0].joint: a joint needs a body on the same entity",
    );
}

#[test]
fn a_joint_needs_a_body_in_a_physics_world() {
    let entity = json!({ "body": {}, "joint": { "kind": "fixed" } });
    assert_refused(
        json!([drone(json!([entity]))]),
        "entities[0].children[0].joint: a joint needs a body in 2D or 3D physics. Give the entity \
         a transform2d or a transform3d",
    );
}

#[test]
fn a_joint_needs_a_body_above_it() {
    let expected = "entities[0].joint: a joint needs a body on an entity above it";
    assert_refused(json!([panel_3d(hinge())]), expected);

    let without_transform = json!({ "children": [panel_3d(hinge())] });
    assert_refused(
        json!([drone(json!([without_transform]))]),
        "entities[0].children[0].children[0].joint: a joint needs a body on an entity above it",
    );
}

#[test]
fn a_joint_finds_the_body_above_a_group_and_a_character_body() {
    let group = json!({ "transform3d": transform_3d(), "children": [panel_3d(hinge())] });
    assert_eq!(load(json!([drone(json!([group]))])), Ok(()));

    let character = json!({
        "transform3d": transform_3d(),
        "character_body": {},
        "collider3d": {},
        "children": [panel_3d(hinge())]
    });
    assert_eq!(load(json!([character])), Ok(()));
}

#[test]
fn a_joint_needs_two_bodies_of_one_dimension() {
    let with_both_transforms = |mut entity: Value| {
        entity["transform2d"] = transform_2d();
        entity["transform3d"] = transform_3d();
        entity
    };
    let mut board = with_both_transforms(torso(json!([panel_3d(hinge())])));
    board["collider2d"] = json!({});
    assert_refused(
        json!([board]),
        "entities[0].children[0].joint: the body above is in 2D physics and this body is in 3D \
         physics. A joint needs two bodies of the same dimension",
    );
    let cart = with_both_transforms(drone(json!([arm_2d(json!({ "kind": "hinge" }))])));
    assert_refused(
        json!([cart]),
        "entities[0].children[0].joint: the body above is in 3D physics and this body is in 2D \
         physics. A joint needs two bodies of the same dimension",
    );
}

#[test]
fn a_2d_joint_cannot_be_a_ball() {
    assert_joint_refused(
        false,
        json!({ "kind": "ball" }),
        ".kind: a 2D joint cannot be a ball. Use fixed, hinge or slider",
    );
}

#[test]
fn an_anchor_and_an_axis_have_one_number_for_each_dimension() {
    assert_joint_refused(
        true,
        json!({ "kind": "fixed", "anchor": [0, 1] }),
        ".anchor: needs 3 finite numbers, because the body is in 3D physics. It got 2",
    );
    assert_joint_refused(
        false,
        json!({ "kind": "fixed", "anchor": [0, 1, 0] }),
        ".anchor: needs 2 finite numbers, because the body is in 2D physics. It got 3",
    );
    assert_joint_refused(
        true,
        json!({ "kind": "hinge", "axis": [1] }),
        ".axis: needs 3 finite numbers, because the body is in 3D physics. It got 1",
    );
    assert_joint_refused(
        true,
        json!({ "kind": "fixed", "anchor": [1e39, 0, 0] }),
        ".anchor: needs 3 finite numbers, because the body is in 3D physics. It got [inf, 0, 0]",
    );
}

#[test]
fn a_3d_hinge_and_a_slider_need_an_axis_that_is_not_zero() {
    assert_joint_refused(
        true,
        json!({ "kind": "hinge" }),
        ".axis: a hinge needs an axis, such as [0, 0, 1]",
    );
    assert_joint_refused(
        true,
        json!({ "kind": "slider" }),
        ".axis: a slider needs an axis, such as [1, 0, 0]",
    );
    assert_joint_refused(
        false,
        json!({ "kind": "slider" }),
        ".axis: a slider needs an axis, such as [1, 0]",
    );
    for kind in ["hinge", "ball", "slider"] {
        assert_joint_refused(
            true,
            json!({ "kind": kind, "axis": [0, 0, 0] }),
            ".axis: the axis must not be zero",
        );
    }
}

/// The square of such a length is 0 in an `f32`, so the axis has no direction.
#[test]
fn an_axis_that_is_too_short_for_a_direction_counts_as_zero() {
    assert_joint_refused(
        true,
        json!({ "kind": "hinge", "axis": [1e-30, 0, 0] }),
        ".axis: the axis must not be zero",
    );
}

#[test]
fn a_joint_refuses_the_fields_of_other_kinds() {
    let axis = json!([0, 0, 1]);
    for (kind, field, value, reason) in [
        ("fixed", "axis", axis.clone(), "a fixed joint has no axis"),
        (
            "fixed",
            "limits",
            json!([0, 1]),
            "a fixed joint has no limits",
        ),
        ("hinge", "limits", json!([0, 1]), "a hinge has no limits"),
        (
            "hinge",
            "swing_degrees",
            json!(10),
            "a hinge has no swing_degrees",
        ),
        (
            "ball",
            "limits_degrees",
            json!([0, 1]),
            "a ball has no limits_degrees",
        ),
        ("ball", "limits", json!([0, 1]), "a ball has no limits"),
        (
            "slider",
            "swing_degrees",
            json!(10),
            "a slider has no swing_degrees",
        ),
        (
            "slider",
            "twist_degrees",
            json!([0, 1]),
            "a slider has no twist_degrees",
        ),
    ] {
        let mut joint = json!({ "kind": kind });
        if kind != "fixed" {
            joint["axis"] = axis.clone();
        }
        joint[field] = value;
        assert_joint_refused(true, joint, &format!(".{field}: {reason}"));
    }
    assert_joint_refused(
        false,
        json!({ "kind": "hinge", "axis": [0, 1] }),
        ".axis: a 2D hinge has no axis",
    );
}

#[test]
fn the_angles_of_a_limit_go_from_the_smaller_to_the_larger() {
    for (joint, field) in [
        (
            json!({ "kind": "hinge", "axis": [0, 0, 1] }),
            "limits_degrees",
        ),
        (json!({ "kind": "ball" }), "twist_degrees"),
    ] {
        for (limits, found) in [
            (json!([10, -80]), "[10, -80]"),
            (json!([5, 5]), "[5, 5]"),
            (json!([-181, 0]), "[-181, 0]"),
            (json!([0, 180.5]), "[0, 180.5]"),
            (json!([0]), "[0]"),
        ] {
            let mut joint = joint.clone();
            joint[field] = limits;
            assert_joint_refused(
                true,
                joint,
                &format!(
                    ".{field}: needs two angles from -180 to 180 with the smaller angle first, \
                     such as [-80, 10]. It got {found}"
                ),
            );
        }
    }
}

#[test]
fn the_distances_of_a_slider_go_from_the_smaller_to_the_larger() {
    for (limits, found) in [
        (json!([2, 1]), "[2, 1]"),
        (json!([0, 1e39]), "[0, inf]"),
        (json!([0, 1, 2]), "[0, 1, 2]"),
    ] {
        assert_joint_refused(
            true,
            json!({ "kind": "slider", "axis": [1, 0, 0], "limits": limits }),
            &format!(
                ".limits: needs two finite distances with the smaller distance first, such as \
                 [0, 1.5]. It got {found}"
            ),
        );
    }
}

#[test]
fn a_swing_is_an_angle_from_1_to_180() {
    for (swing, found) in [(json!(0), "0"), (json!(180.5), "180.5")] {
        assert_joint_refused(
            true,
            json!({ "kind": "ball", "swing_degrees": swing }),
            &format!(
                ".swing_degrees: needs an angle from 1 to 180. For a joint that only twists, use \
                 a hinge. It got {found}"
            ),
        );
    }
}

#[test]
fn a_rest_pose_has_the_form_of_the_transform() {
    let rest_2d = json!({ "position": [0, 0], "rotation": 0 });
    let rest_3d = json!({ "position": [0, 0, 0], "rotation": [0, 0, 0, 1] });
    assert_joint_refused(
        true,
        json!({ "kind": "fixed", "rest": rest_2d }),
        ".rest: needs a position and a rotation in the form of transform3d, because the body is \
         in 3D physics",
    );
    assert_joint_refused(
        false,
        json!({ "kind": "fixed", "rest": rest_3d }),
        ".rest: needs a position and a rotation in the form of transform2d, because the body is \
         in 2D physics",
    );
    assert_joint_refused(
        true,
        json!({ "kind": "fixed", "rest": { "position": [1e39, 0, 0], "rotation": [0, 0, 0, 1] } }),
        ".rest: the numbers must be finite, and a 3D rotation must not be zero",
    );
    assert_joint_refused(
        true,
        json!({ "kind": "fixed", "rest": { "position": [0, 0, 0], "rotation": [0, 0, 0, 0] } }),
        ".rest: the numbers must be finite, and a 3D rotation must not be zero",
    );
}

#[test]
fn a_joint_with_an_unknown_field_is_refused() {
    let error = load(json!([drone(json!([panel_3d(
        json!({ "kind": "fixed", "limit": [0, 1] })
    )]))]))
    .unwrap_err();
    assert!(
        error.starts_with("entities[0].children[0].joint.limit: unknown field `limit`"),
        "{error}"
    );
}

#[test]
fn an_older_scene_or_prefab_cannot_have_a_joint() {
    let entity = drone(json!([panel_3d(hinge())]));
    let scene = json!({ "version": 23, "entities": [entity.clone()] });
    let error = serde_json::from_value::<SceneDocument>(scene).unwrap_err();
    assert_eq!(
        error.to_string(),
        "entities[0].children[0].joint: joint needs scene version 24"
    );
    let prefab = json!({ "version": 23, "root": entity });
    let error = serde_json::from_value::<PrefabDocument>(prefab).unwrap_err();
    assert_eq!(
        error.to_string(),
        "root.children[0].joint: joint needs prefab version 24"
    );
    let scene = json!({
        "version": 23,
        "entities": [{ "prefab": PREFAB, "props": { "Joint": { "enabled": false } } }]
    });
    let error = serde_json::from_value::<SceneDocument>(scene).unwrap_err();
    assert_eq!(
        error.to_string(),
        "entities[0].props.Joint: joint needs scene version 24"
    );
}
