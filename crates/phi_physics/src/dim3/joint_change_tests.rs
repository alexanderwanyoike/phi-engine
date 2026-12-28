//! A joint comes, changes and goes with its component, its bodies and their scale.

use phi_core::{Quat, Vec3};
use phi_scene::{
    export_scene, load_scene_into_world, set_parent, Body, BodyKind, Joint, JointKind, JointRest,
    KeepTransform,
};
use serde_json::{json, Value};

use super::joint_scene::{assert_near, assert_place, at, on_a_base, panel, placed, JointScene};

const EDGE: [f32; 3] = [-0.5, 0.0, 0.0];

fn hinge() -> Value {
    json!({ "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE, "limits_degrees": [-60, 10] })
}

fn set_limits(joint: &mut Joint, limits: [f32; 2]) {
    let JointKind::Hinge { limits_degrees, .. } = &mut joint.kind else {
        panic!("the joint is a hinge");
    };
    *limits_degrees = Some(limits);
}

#[test]
fn a_new_limit_wakes_the_panel_and_keeps_the_joint_and_its_zero() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(600);
    assert!(scene.body("Panel").is_sleeping());
    let joints = scene.rapier_joints();

    set_limits(scene.joint("Panel"), [-30.0, 10.0]);
    scene.step(600);
    assert_near(scene.angle("Panel", Vec3::Z), -30.0, 0.5);
    assert_eq!(scene.rapier_joints(), joints);
}

#[test]
fn an_unchanged_joint_lets_its_body_sleep() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(600);
    for _ in 0..60 {
        scene.step(1);
        assert!(scene.body("Panel").is_sleeping());
    }
}

/// The panel hangs at 60 degrees. It must not jump when the hinge moves to its centre.
#[test]
fn a_new_anchor_holds_the_panel_where_it_is() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(600);
    let centre = scene.point("Panel", [0.0; 3]);
    scene.joint("Panel").anchor = Vec3::ZERO;
    for _ in 0..60 {
        scene.step(1);
        assert_place(scene.point("Panel", [0.0; 3]), centre.to_array(), 0.002);
    }
    assert_near(scene.angle("Panel", Vec3::Z), -60.0, 0.5);
}

#[test]
fn a_new_scale_moves_the_anchor_with_the_edge_of_the_panel() {
    for name in ["Panel", "Base"] {
        let mut scene = JointScene::new(on_a_base(panel(hinge())));
        scene.step(600);
        scene.local(name).scale = Vec3::splat(2.0);
        scene.step(1);
        let edge = scene.point("Panel", EDGE);
        scene.push("Panel", Vec3::Y * 80.0, None);
        scene.step(15);
        assert!(scene.angle("Panel", Vec3::Z) > -50.0, "{name}");
        assert_place(scene.point("Panel", EDGE), edge.to_array(), 0.01);
    }
}

#[test]
fn a_door_that_swings_below_a_turned_and_scaled_parent_keeps_one_joint() {
    for scale in [[1.3, 1.3, 1.3], [1.5, 0.7, 1.1]] {
        let mut frame = on_a_base(panel(hinge()));
        frame[0]["transform3d"] = placed([1.0, 2.0, 3.0], Quat::from_rotation_y(0.7), scale);
        let mut scene = JointScene::new(frame);
        scene.step(1);
        let joints = scene.rapier_joints();
        assert_eq!(joints.len(), 1);
        for step in 0..300 {
            if step % 60 == 0 {
                scene.push("Panel", Vec3::Y * 20.0, None);
            }
            scene.step(1);
            assert_eq!(scene.rapier_joints(), joints, "{scale:?}");
        }
    }
}

#[test]
fn a_disabled_joint_lets_the_panel_fall_and_holds_it_again_where_it_is() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(60);
    scene.joint("Panel").enabled = false;
    scene.step(30);
    assert!(scene.rapier_joints().is_empty());
    let fallen = scene.point("Panel", EDGE);
    assert!(fallen.y < -0.5, "{fallen}");

    scene.joint("Panel").enabled = true;
    scene.step(1);
    let edge = scene.point("Panel", EDGE);
    scene.step(300);
    assert_place(scene.point("Panel", EDGE), edge.to_array(), 0.01);
}

#[test]
fn a_joint_goes_with_its_component_and_with_its_bodies() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(1);
    assert_eq!(scene.rapier_joints().len(), 1);
    let entity = scene.id("Panel");
    let joint = scene.world.remove_component::<Joint>(entity).unwrap();
    scene.step(1);
    assert!(scene.rapier_joints().is_empty());

    scene.world.insert_component(entity, joint);
    scene.step(1);
    assert_eq!(scene.rapier_joints().len(), 1);
    let base = scene.id("Base");
    phi_scene::despawn_tree(&mut scene.world, base);
    scene.step(1);
    assert!(scene.rapier_joints().is_empty());
}

#[test]
fn a_joint_exists_only_with_a_dynamic_body() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    let entity = scene.id("Panel");
    for (kind, count) in [
        (BodyKind::Kinematic, 0),
        (BodyKind::Dynamic, 1),
        (BodyKind::Static, 0),
    ] {
        let body = Body {
            kind,
            ..Default::default()
        };
        scene.world.insert_component(entity, body);
        scene.step(1);
        assert_eq!(scene.rapier_joints().len(), count, "{kind:?}");
    }
}

#[test]
fn only_a_body_with_a_joint_gets_more_solver_iterations() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(1);
    assert_eq!(scene.body("Panel").additional_solver_iterations(), 4);
    scene.joint("Panel").enabled = false;
    scene.step(1);
    assert_eq!(scene.body("Panel").additional_solver_iterations(), 0);
}

/// The two boxes are at the same place, so a contact pushes them apart.
#[test]
fn joined_bodies_collide_only_after_the_break() {
    let shape = json!({ "shape": { "box": { "half_extents": [0.4, 0.4, 0.4] } } });
    let mut entities = on_a_base(panel(json!({ "kind": "fixed" })));
    entities[0]["collider3d"] = shape.clone();
    entities[0]["children"][0]["collider3d"] = shape;
    entities[0]["children"][0]["transform3d"] = at([0.1, 0.0, 0.0]);
    let mut scene = JointScene::weightless(entities);
    scene.step(60);
    assert_place(scene.point("Panel", [0.0; 3]), [0.1, 0.0, 0.0], 1e-3);

    scene.joint("Panel").enabled = false;
    scene.step(60);
    assert!(scene.point("Panel", [0.0; 3]).length() > 0.5);
}

#[test]
fn a_joint_with_no_body_above_warns_once_and_works_again_later() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(1);
    let [base, entity] = ["Base", "Panel"].map(|name| scene.id(name));
    let mut run = |parent| {
        set_parent(&mut scene.world, entity, parent, KeepTransform::World).unwrap();
        let log = phi_test_log::log_text_at(tracing::Level::WARN, || scene.step(30));
        (log, scene.rapier_joints().len())
    };
    let warning = format!(
        "The joint of \"Panel\" (entity {}) has no effect, because no 3D body is above it",
        entity.to_u64()
    );
    let (lost, count) = run(None);
    assert_eq!((lost.matches(&warning).count(), count), (1, 0), "{lost}");
    let (back, count) = run(Some(base));
    assert_eq!((back.as_str(), count), ("", 1));
    let (lost, _) = run(None);
    assert_eq!(lost.matches(&warning).count(), 1, "{lost}");
}

#[test]
fn a_joint_without_its_own_body_warns_once() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    let entity = scene.id("Panel");
    scene.world.remove_component::<Body>(entity).unwrap();
    let log = phi_test_log::log_text_at(tracing::Level::WARN, || scene.step(30));
    let warning = format!(
        "The joint of \"Base/Panel\" (entity {}) has no effect, because the entity has no body",
        entity.to_u64()
    );
    assert_eq!(log.matches(&warning).count(), 1, "{log}");
    assert!(scene.rapier_joints().is_empty());
}

#[test]
fn a_joint_from_code_takes_its_pose_as_the_rest_pose() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    let entity = scene.id("Panel");
    scene.world.remove_component::<JointRest>(entity);
    scene.local("Panel").rotation = Quat::from_rotation_z(-0.5);
    scene.step(900);
    let zero = -0.5_f32.to_degrees();
    assert_near(scene.angle("Panel", Vec3::Z), zero - 60.0, 0.5);
    let file = serde_json::to_value(export_scene(&scene.world).unwrap()).unwrap();
    let rest = &file["entities"][0]["children"][0]["joint"]["rest"];
    assert_eq!(rest["rotation"], json!(Quat::from_rotation_z(-0.5)));
}

#[test]
fn a_joint_below_another_body_takes_a_new_rest_pose() {
    let mut joint = hinge();
    joint["limits_degrees"] = json!([-20, 10]);
    let mut entities = on_a_base(panel(joint));
    let mut other = entities[0].clone();
    other["name"] = json!("Other");
    other["children"] = json!([]);
    entities.as_array_mut().unwrap().push(other);
    let mut scene = JointScene::new(entities);
    scene.step(600);
    assert_near(scene.angle("Panel", Vec3::Z), -20.0, 0.5);

    let [other, entity] = ["Other", "Panel"].map(|name| scene.id(name));
    set_parent(&mut scene.world, entity, Some(other), KeepTransform::World).unwrap();
    scene.step(600);
    assert_near(scene.angle("Panel", Vec3::Z), -40.0, 1.0);
}

#[test]
fn a_scene_that_loads_again_makes_its_joints_again() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    let file = export_scene(&scene.world).unwrap();
    for _ in 0..3 {
        scene.step(600);
        assert_near(scene.angle("Panel", Vec3::Z), -60.0, 0.5);
        assert_eq!(scene.rapier_joints().len(), 1);
        assert_eq!(scene.body("Panel").additional_solver_iterations(), 4);
        load_scene_into_world(&mut scene.world, &file).unwrap();
    }
}

/// The panel appears between two steps, and the base moves on in the same frame.
#[test]
fn a_panel_that_appears_on_a_moving_base_has_no_gap() {
    let mut scene = JointScene::weightless(on_a_base(panel(json!({ "kind": "fixed" }))));
    let entity = scene.id("Panel");
    let body = scene.world.remove_component::<Body>(entity).unwrap();
    let collider = scene
        .world
        .remove_component::<phi_scene::Collider3D>(entity)
        .unwrap();
    let move_on = |scene: &mut JointScene, add: bool| {
        scene.physics.prepare_step(&mut scene.world);
        scene.local("Base").position.x += 4.0 / 60.0;
        if add {
            scene.world.insert_component(entity, body);
            scene.world.insert_component(entity, collider.clone());
        }
        scene.physics.step(&mut scene.world);
    };
    for _ in 0..5 {
        move_on(&mut scene, false);
    }
    move_on(&mut scene, true);
    for _ in 0..60 {
        move_on(&mut scene, false);
    }
    let gap = scene.point("Panel", [0.0; 3]) - scene.point("Base", [0.5, 0.0, 0.0]);
    assert!(gap.length() < 0.002, "{gap}");
}

/// The panel keeps the velocity that it had as a kinematic body (docs/ARCHITECTURE.md, "release").
#[test]
fn a_released_panel_starts_with_the_velocity_of_the_drone() {
    for joint in [json!({ "kind": "fixed" }), hinge()] {
        let mut scene = JointScene::weightless(on_a_base(panel(joint)));
        let entity = scene.id("Panel");
        let mut body = *scene.world.get_component::<Body>(entity).unwrap();
        body.linear_damping = 0.0;
        body.angular_damping = 0.0;
        let mut step = |scene: &mut JointScene, kind| {
            scene.physics.prepare_step(&mut scene.world);
            scene.local("Base").position.x += 4.0 / 60.0;
            body.kind = kind;
            scene.world.insert_component(entity, body);
            scene.physics.step(&mut scene.world);
        };
        for _ in 0..5 {
            step(&mut scene, BodyKind::Kinematic);
        }
        for _ in 0..30 {
            step(&mut scene, BodyKind::Dynamic);
            let body = scene.body("Panel");
            assert_place(
                Vec3::from_array(body.linvel().to_array()),
                [4.0, 0.0, 0.0],
                0.005,
            );
            assert!(body.angvel().length() < 0.005, "{:?}", body.angvel());
        }
        assert_eq!(scene.rapier_joints().len(), 1);
    }
}
