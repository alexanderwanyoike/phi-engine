//! A 2D collider without its own body joins the nearest body above it. It cannot join a 3D body.

use std::collections::BTreeMap;

use phi_core::World;
use phi_scene::{load_scene_into_world, PrefabDocument, PrefabLibrary, SceneDocument};
use serde_json::{json, Value};

const PREFAB: &str = "prefabs/cart.pfb";

fn transform_2d() -> Value {
    json!({ "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 })
}

fn transform_3d() -> Value {
    json!({ "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] })
}

fn flag() -> Value {
    json!({ "name": "Flag", "transform2d": transform_2d(), "collider2d": {} })
}

/// A body with both transforms is a 3D body.
fn cart(children: Value) -> Value {
    json!({
        "name": "Cart",
        "transform2d": transform_2d(),
        "transform3d": transform_3d(),
        "body": {},
        "children": children
    })
}

fn load(entities: Value, prefab_root: Value) -> Result<(), String> {
    let prefab = serde_json::from_value::<PrefabDocument>(json!({
        "version": 7,
        "root": prefab_root
    }))
    .map_err(|error| error.to_string())?;
    let mut world = World::new();
    world.insert_resource(
        PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap(),
    );
    let scene = json!({ "version": 7, "entities": entities });
    let scene = serde_json::from_value::<SceneDocument>(scene).map_err(|e| e.to_string())?;
    load_scene_into_world(&mut world, &scene)
        .map(drop)
        .map_err(|error| error.to_string())
}

fn load_scene(entities: Value) -> Result<(), String> {
    load(entities, json!({}))
}

#[test]
fn a_2d_collider_below_a_3d_body_with_both_transforms_is_refused() {
    let expected = "entities[0].children[0].collider2d: the 2D collider of \"Flag\" cannot join \
         the 3D body \"Cart\" (entities[0]). Give the collider its own body, or remove \
         transform3d from the 3D body";
    assert_eq!(
        load_scene(json!([cart(json!([flag()]))])),
        Err(expected.to_owned())
    );
}

#[test]
fn the_advice_for_a_3d_body_with_a_collider_gives_a_scene_that_loads() {
    let mut cart = cart(json!([flag()]));
    let fields = cart.as_object_mut().unwrap();
    fields.remove("body");
    fields.insert("character_body".to_owned(), json!({}));
    fields.insert("collider3d".to_owned(), json!({}));
    let error = load_scene(json!([cart])).unwrap_err();
    assert!(
        error.ends_with(
            "or remove transform3d from the 3D body and change its collider3d to a collider2d"
        ),
        "{error}"
    );

    let fields = cart.as_object_mut().unwrap();
    fields.remove("transform3d");
    fields.remove("collider3d");
    fields.insert("collider2d".to_owned(), json!({}));
    assert_eq!(load_scene(json!([cart])), Ok(()));
}

#[test]
fn a_group_with_a_2d_transform_does_not_hide_the_3d_body() {
    let group = json!({ "transform2d": transform_2d(), "children": [flag()] });
    let error = load_scene(json!([cart(json!([group]))])).unwrap_err();
    assert!(
        error.starts_with("entities[0].children[0].children[0].collider2d: "),
        "{error}"
    );
}

#[test]
fn a_prefab_file_with_the_mix_is_refused_also_when_no_scene_places_it() {
    let model = json!({ "model": "assets/models/wheel.glb" });
    let expected = "root.children[1].collider2d: the 2D collider of \"Flag\" cannot join the 3D \
         body \"Cart\" (root). Give the collider its own body, or remove transform3d from the 3D \
         body";
    assert_eq!(
        load(json!([]), cart(json!([model, flag()]))),
        Err(expected.to_owned())
    );
}

#[test]
fn a_prefab_below_a_3d_body_of_the_scene_is_refused() {
    let place = json!([cart(json!([{ "prefab": PREFAB }]))]);
    let error = load(place, flag()).unwrap_err();
    assert!(
        error.starts_with(
            "prefab prefabs/cart.pfb has invalid physics: root.collider2d: the 2D collider of \
             \"Flag\" cannot join the 3D body \"Cart\" (entities[0])."
        ),
        "{error}"
    );
}

#[test]
fn the_transform_of_a_placement_can_change_the_dimension_of_the_root_body() {
    let mut root = cart(json!([flag()]));
    root.as_object_mut().unwrap().remove("transform3d");
    let place = |transform3d: Value| json!([{ "prefab": PREFAB, "transform3d": transform3d }]);

    assert_eq!(load(place(json!({})), root.clone()), Ok(()));
    let expected = "prefab prefabs/cart.pfb has invalid physics: root.children[0].collider2d: \
         the 2D collider of \"Flag\" cannot join the 3D body \"Cart\" (root of the prefab at \
         entities[0]). Give the collider its own body, or remove transform3d from the placement \
         of the 3D body";
    assert_eq!(
        load(place(json!({ "position": [1, 0, 0] })), root),
        Err(expected.to_owned())
    );
}

#[test]
fn the_props_of_a_placement_cannot_add_a_body_to_the_collider() {
    let place = json!([cart(json!([{ "prefab": PREFAB, "props": { "Body": {} } }]))]);
    let error = load(place, flag()).unwrap_err();
    assert!(error.contains("has no component Body"), "{error}");
}

#[test]
fn a_2d_collider_that_does_not_join_the_3d_body_still_loads() {
    let mut own_body = flag();
    own_body["body"] = json!({});
    let body_2d = json!({ "transform2d": transform_2d(), "body": {}, "children": [flag()] });
    let group_without_transform = json!({ "children": [flag()] });
    let mut cart_2d = cart(json!([flag()]));
    cart_2d.as_object_mut().unwrap().remove("transform3d");
    let mut cart_without_2d = cart(json!([flag()]));
    cart_without_2d
        .as_object_mut()
        .unwrap()
        .remove("transform2d");
    for (name, entities) in [
        ("its own body", json!([cart(json!([own_body]))])),
        ("a 2D body between", json!([cart(json!([body_2d]))])),
        (
            "a group without a transform",
            json!([cart(json!([group_without_transform]))]),
        ),
        ("a 2D body", json!([cart_2d])),
        ("a 3D body without a 2D transform", json!([cart_without_2d])),
    ] {
        assert_eq!(load_scene(entities), Ok(()), "{name}");
    }
}

/// A body with both transforms and a 2D collider is a 2D body.
fn board(children: Value) -> Value {
    json!({
        "name": "Board",
        "transform2d": transform_2d(),
        "transform3d": transform_3d(),
        "body": {},
        "collider2d": {},
        "children": children
    })
}

fn peg() -> Value {
    json!({ "name": "Peg", "transform3d": transform_3d(), "collider3d": {} })
}

#[test]
fn a_3d_collider_below_a_2d_body_with_both_transforms_is_refused() {
    let expected = "entities[0].children[0].collider3d: the 3D collider of \"Peg\" cannot join \
         the 2D body \"Board\" (entities[0]). Give the collider its own body, or move it below a \
         3D body";
    assert_eq!(
        load_scene(json!([board(json!([peg()]))])),
        Err(expected.to_owned())
    );
}

#[test]
fn a_prefab_file_with_a_3d_collider_below_a_2d_body_is_refused() {
    let expected = "root.children[0].collider3d: the 3D collider of \"Peg\" cannot join the 2D \
         body \"Board\" (root). Give the collider its own body, or move it below a 3D body";
    assert_eq!(
        load(json!([]), board(json!([peg()]))),
        Err(expected.to_owned())
    );
}

#[test]
fn a_prefab_with_a_3d_collider_below_a_2d_body_of_the_scene_is_refused() {
    let place = json!([board(json!([{ "prefab": PREFAB }]))]);
    let error = load(place, peg()).unwrap_err();
    assert!(
        error.starts_with(
            "prefab prefabs/cart.pfb has invalid physics: root.collider3d: the 3D collider of \
             \"Peg\" cannot join the 2D body \"Board\" (entities[0])."
        ),
        "{error}"
    );
}

#[test]
fn a_3d_collider_that_does_not_join_the_2d_body_still_loads() {
    let mut own_body = peg();
    own_body["body"] = json!({});
    let body_3d = json!({ "transform3d": transform_3d(), "body": {}, "children": [peg()] });
    let mut board_2d = board(json!([peg()]));
    board_2d.as_object_mut().unwrap().remove("transform3d");
    for (name, entities) in [
        ("its own body", json!([board(json!([own_body]))])),
        ("a 3D body between", json!([board(json!([body_3d]))])),
        ("a 2D body without a 3D transform", json!([board_2d])),
    ] {
        assert_eq!(load_scene(entities), Ok(()), "{name}");
    }
}

#[test]
fn a_group_with_a_3d_transform_does_not_hide_the_2d_body() {
    let group = json!({ "transform3d": transform_3d(), "children": [peg()] });
    let error = load_scene(json!([board(json!([group]))])).unwrap_err();
    assert!(
        error.starts_with("entities[0].children[0].children[0].collider3d: "),
        "{error}"
    );
}

#[test]
fn the_transform_of_a_placement_can_make_a_2d_root_body_that_a_3d_collider_cannot_join() {
    let mut root = board(json!([peg()]));
    root.as_object_mut().unwrap().remove("transform3d");
    let place = |transform3d: Value| json!([{ "prefab": PREFAB, "transform3d": transform3d }]);

    assert_eq!(load(place(json!({})), root.clone()), Ok(()));
    let error = load(place(json!({ "position": [1, 0, 0] })), root).unwrap_err();
    assert!(
        error.starts_with(
            "prefab prefabs/cart.pfb has invalid physics: root.children[0].collider3d: the 3D \
             collider of \"Peg\" cannot join the 2D body \"Board\" (root of the prefab at \
             entities[0])."
        ),
        "{error}"
    );
}
