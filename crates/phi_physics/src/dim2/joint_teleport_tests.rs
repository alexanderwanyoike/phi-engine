//! A teleport takes the 2D bodies that are joined to the teleported body, with no speed.

use phi_core::Vec2;
use phi_scene::PhysicsTeleport2D;
use serde_json::json;

use super::joint_panel::{assert_place, on_a_base, panel, EDGE};
use super::joint_scene::JointScene;

#[test]
fn a_teleport_of_a_base_takes_its_panel_with_no_speed() {
    let hinge = json!({ "kind": "hinge", "anchor": EDGE });
    let mut scene = JointScene::weightless(on_a_base(panel(hinge)));
    scene.step(2);
    scene.push("Panel", Vec2::Y * 30.0, None);
    scene.step(10);
    let motion = |scene: &JointScene| {
        let body = scene.body("Panel");
        body.linvel().length() + body.angvel().abs()
    };
    assert!(motion(&scene) > 0.1, "the panel does not swing");

    let place = Vec2::new(40.0, -3.0);
    let base = scene.id("Base");
    let local = scene.local("Base");
    local.position = place;
    local.rotation = 1.1;
    scene.world.insert_component(base, PhysicsTeleport2D);
    scene.step(1);
    assert!(motion(&scene) < 1.0e-3, "{}", motion(&scene));
    assert_place(scene.point("Panel", EDGE), place.to_array(), 1.0e-3);
}
