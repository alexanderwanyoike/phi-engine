//! Tests how scene files hold trees of entities.

use phi_core::{Entity, Name, Quat, Transform3D, World};
use phi_scene::{export_scene, load_scene_into_world, ChildOf, Children, SceneDocument};
use serde_json::{json, Value};

fn scene_with(entities: &Value) -> SceneDocument {
    serde_json::from_value(json!({ "version": 24, "entities": entities })).unwrap()
}

fn exported_entities(world: &World) -> Value {
    serde_json::to_value(export_scene(world).unwrap()).unwrap()["entities"].clone()
}

fn name(world: &World, entity: Entity) -> &str {
    &world.get_component::<Name>(entity).unwrap().0
}

fn child_names(world: &World, parent: Entity) -> Vec<&str> {
    world
        .get_component::<Children>(parent)
        .map_or(&[][..], Children::as_slice)
        .iter()
        .map(|&child| name(world, child))
        .collect()
}

fn find(world: &World, wanted: &str) -> Entity {
    world
        .entities()
        .into_iter()
        .find(|&entity| name(world, entity) == wanted)
        .unwrap_or_else(|| panic!("no entity with the name {wanted}"))
}

fn transform2d(x: f32, y: f32) -> Value {
    json!({ "position": [x, y], "rotation": 0.5, "scale": [1.0, 1.5], "z": 0.25 })
}

fn transform3d(x: f32, y: f32, z: f32) -> Value {
    json!({ "position": [x, y, z], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 2.0, 1.0] })
}

#[test]
fn a_scene_refuses_an_invalid_3d_rotation_at_its_field_path() {
    for rotation in [json!([0, 0, 0, 0]), json!([1e39, 0, 0, 1])] {
        let mut transform = transform3d(0.0, 0.0, 0.0);
        transform["rotation"] = rotation;
        let error = serde_json::from_value::<SceneDocument>(json!({
            "version": 4,
            "entities": [{ "children": [{}, { "transform3d": transform }] }]
        }))
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("entities[0].children[1].transform3d.rotation"),
            "{error}"
        );
        assert!(error.contains("finite and not zero"), "{error}");
    }
}

#[test]
fn a_scene_uses_the_unit_rotation_of_a_nonunit_quaternion() {
    let mut transform = transform3d(0.0, 0.0, 0.0);
    transform["rotation"] = json!([2, 0, 0, 2]);
    let scene = scene_with(&json!([{ "transform3d": transform }]));
    let mut world = World::new();
    let entities = load_scene_into_world(&mut world, &scene).unwrap();
    let actual = world.get_component::<Transform3D>(entities[0]).unwrap();
    let half = std::f32::consts::FRAC_1_SQRT_2;
    assert_eq!(actual.rotation, Quat::from_xyzw(half, 0.0, 0.0, half));
}

fn color() -> Value {
    json!({ "r": 0.5, "g": 0.25, "b": 1.0, "a": 1.0 })
}

fn sprite() -> Value {
    json!({ "color": color(), "emissive": 2.0, "shape": "triangle", "visible": true })
}

fn mesh() -> Value {
    json!({
        "shape": "cylinder",
        "material": {
            "albedo": color(),
            "metallic": 0.25,
            "roughness": 0.5,
            "emissive": color(),
            "emissive_strength": 1.5,
            "alpha_mode": "mask",
            "alpha_cutoff": 0.25,
            "double_sided": true
        },
        "visible": true
    })
}

#[test]
fn a_2d_tree_is_the_same_after_a_load_and_an_export() {
    let entities = json!([
        {
            "name": "ship",
            "tag": "player",
            "transform2d": transform2d(1.0, 2.0),
            "sprite2d": sprite(),
            "scripts": [{ "component": "Ship", "props": { "speed": 4.0 } }],
            "children": [
                { "name": "turret", "transform2d": transform2d(0.0, 0.5), "sprite2d": sprite() },
                { "name": "flame", "transform2d": transform2d(0.0, -0.5), "sprite2d": sprite() }
            ]
        },
        { "name": "rock", "transform2d": transform2d(-3.0, 4.0), "sprite2d": sprite() }
    ]);
    let mut world = World::new();

    load_scene_into_world(&mut world, &scene_with(&entities)).unwrap();

    assert_eq!(exported_entities(&world), entities);
}

#[test]
fn a_3d_tree_with_grandchildren_is_the_same_after_a_load_and_an_export() {
    let entities = json!([
        {
            "name": "player",
            "transform3d": transform3d(0.0, 0.5, 0.0),
            "children": [
                { "name": "body", "transform3d": transform3d(0.0, 0.0, 0.0), "mesh3d": mesh() },
                {
                    "name": "camera-pivot",
                    "transform3d": transform3d(0.0, 1.25, 0.0),
                    "children": [
                        {
                            "name": "camera-arm",
                            "transform3d": transform3d(0.0, 5.0, 10.5),
                            "point_light": { "color": color(), "intensity": 6.0, "radius": 4.0, "shadows": false, "shadow_depth_bias": 0.08_f32, "shadow_normal_bias": 0.6_f32 }
                        }
                    ]
                }
            ]
        }
    ]);
    let mut world = World::new();

    load_scene_into_world(&mut world, &scene_with(&entities)).unwrap();

    assert_eq!(exported_entities(&world), entities);
}

#[test]
fn a_load_links_each_child_to_its_parent_in_the_order_of_the_file() {
    let entities = json!([
        {
            "name": "parent",
            "children": [
                { "name": "first" },
                { "name": "second", "children": [{ "name": "grandchild" }] },
                { "name": "third" }
            ]
        }
    ]);
    let mut world = World::new();
    // A load into a world that had entities reuses their slots in another order.
    for _ in 0..6 {
        world.spawn();
    }

    let loaded = load_scene_into_world(&mut world, &scene_with(&entities)).unwrap();

    let loaded_names: Vec<&str> = loaded.iter().map(|&entity| name(&world, entity)).collect();
    assert_eq!(
        loaded_names,
        ["parent", "first", "second", "grandchild", "third"]
    );
    let parent = find(&world, "parent");
    assert_eq!(child_names(&world, parent), ["first", "second", "third"]);
    let second = find(&world, "second");
    assert_eq!(child_names(&world, second), ["grandchild"]);
    let grandchild = find(&world, "grandchild");
    assert_eq!(
        world
            .get_component::<ChildOf>(grandchild)
            .map(ChildOf::parent),
        Some(second)
    );
    assert!(world.get_component::<ChildOf>(parent).is_none());
}

#[test]
fn a_field_that_a_child_does_not_have_is_an_error_with_its_path() {
    let error = serde_json::from_value::<SceneDocument>(json!({
        "version": 4,
        "entities": [{ "name": "ship", "children": [{ "name": "turret", "colour": "red" }] }]
    }))
    .unwrap_err()
    .to_string();

    assert!(error.contains("entities[0].children[0]"), "{error}");
    assert!(error.contains("colour"), "{error}");
}
