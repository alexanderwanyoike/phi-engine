//! An exported scene has the body and the collider that a command set in the running game.

use std::collections::BTreeMap;

use phi_core::{Entity, Name, World};
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, Body, BodyKind, Collider2D,
    PrefabDocument, PrefabLibrary, SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

const PREFAB: &str = "prefabs/cart.pfb";

fn transform() -> Value {
    json!({ "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 })
}

/// A cart of the scene and a cart of a prefab, each with one wheel.
fn world_with_carts() -> World {
    let cart = |name: &str, wheel: &str| {
        json!({
            "name": name,
            "transform2d": transform(),
            "children": [{ "name": wheel, "transform2d": transform() }]
        })
    };
    let prefab: PrefabDocument = serde_json::from_value(
        json!({ "version": 7, "root": cart("Prefab cart", "Prefab wheel") }),
    )
    .unwrap();
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 7,
        "entities": [cart("Cart", "Wheel"), { "prefab": PREFAB }]
    }))
    .unwrap();
    let mut world = World::new();
    let prefabs = BTreeMap::from([(PREFAB.to_owned(), prefab)]);
    world.insert_resource(PrefabLibrary::new(prefabs).unwrap());
    load_scene_into_world(&mut world, &scene).unwrap();
    world
}

fn id(world: &World, name: &str) -> u64 {
    let names = world.query::<Name>();
    let found: Option<(Entity, _)> = names.into_iter().find(|(_, found)| found.0 == name);
    found.unwrap().0.to_u64()
}

#[test]
fn an_export_has_the_changes_of_a_child_and_of_a_prefab_instance() {
    let mut world = world_with_carts();
    for (cart, wheel) in [("Cart", "Wheel"), ("Prefab cart", "Prefab wheel")] {
        let body = Some(Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        });
        let id_of_cart = id(&world, cart);
        apply_scene_command(
            &mut world,
            SceneCommand::SetBody {
                id: id_of_cart,
                body,
            },
        )
        .unwrap();
        let collider = Some(Collider2D::default());
        let id = id(&world, wheel);
        apply_scene_command(&mut world, SceneCommand::SetCollider2D { id, collider }).unwrap();
    }

    let file = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    for (index, name) in ["Cart", "Prefab cart"].into_iter().enumerate() {
        let cart = &file["entities"][index];
        assert_eq!(cart["name"], name);
        assert_eq!(cart["body"]["kind"], "dynamic");
        assert!(cart["children"][0]["collider2d"].is_object(), "{cart}");
    }
    let scene: SceneDocument = serde_json::from_value(file).unwrap();
    load_scene_into_world(&mut World::new(), &scene).unwrap();
}
