//! Agents read and change the tree of entities.

use phi_core::{App, Entity, Name, Quat, Transform2D, Transform3D};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{
    render_world_transform_2d, render_world_transform_3d, set_parent, Body, BodyKind,
    InterpolatedPose2D, InterpolatedPose3D, KeepTransform, PhysicsInterpolationEnabled,
    PhysicsTeleport2D, PhysicsTeleport3D, PrefabInstance,
};
use serde_json::{json, Value};

struct Game {
    app: App,
    rpc: RpcDispatcher,
}

impl Game {
    fn new() -> Self {
        let project = ProjectFolder::new(std::env::temp_dir());
        Self {
            app: App::new(),
            rpc: RpcDispatcher::new(64, 64, project),
        }
    }

    fn add(&mut self, name: &str, parent: Option<Entity>) -> Entity {
        let world = &mut self.app.world;
        let entity = world.spawn();
        world.insert_component(entity, Name(name.to_owned()));
        set_parent(world, entity, parent, KeepTransform::Local).unwrap();
        entity
    }

    fn add_3d(&mut self, name: &str, parent: Option<Entity>, transform: Transform3D) -> Entity {
        let entity = self.add(name, parent);
        self.app.world.insert_component(entity, transform);
        entity
    }

    /// The entry of `entity` in `scene.list`, which must be the same in `scene.tree`.
    fn entry(&mut self, entity: Entity) -> Value {
        let [listed, in_tree] = ["scene.list", "scene.tree"].map(|method| {
            let answer = self.rpc.dispatch(&mut self.app, method, json!({})).unwrap();
            let entities = answer["entities"].as_array().unwrap();
            entities
                .iter()
                .find(|entry| entry["id"] == entity.to_u64())
                .unwrap()
                .clone()
        });
        assert_eq!(listed, in_tree);
        listed
    }
}

fn call(game: &mut Game, method: &str, params: Value) -> Result<Value, (i32, String)> {
    game.rpc
        .dispatch_with_code(&mut game.app, method, params)
        .map_err(|error| (error.code, error.message))
}

fn turned_and_doubled() -> Transform3D {
    Transform3D::from_xyz(10.0, 0.0, 0.0)
        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
        .with_uniform_scale(2.0)
}

fn assert_near(actual: &Value, expected: &[f64]) {
    let numbers = actual.as_array().unwrap_or_else(|| panic!("{actual}"));
    assert_eq!(numbers.len(), expected.len(), "{actual}");
    for (number, expected) in numbers.iter().zip(expected) {
        assert!(
            (number.as_f64().unwrap() - expected).abs() < 1e-5,
            "{actual}, not {expected:?}"
        );
    }
}

#[test]
fn the_list_shows_the_place_of_each_entity_in_the_tree() {
    let mut game = Game::new();
    let root = game.add("root", None);
    let [first, second] = ["first", "second"].map(|name| game.add(name, Some(root)));
    let path = "prefabs/lamp.pfb".to_owned();
    game.app
        .world
        .insert_component(first, PrefabInstance { path });

    let entry = game.entry(root);
    assert_eq!(entry["parent"], Value::Null);
    assert_eq!(entry["children"], json!([first.to_u64(), second.to_u64()]));
    assert!(entry.get("prefab").is_none());

    let entry = game.entry(first);
    assert_eq!(entry["parent"], root.to_u64());
    assert_eq!(entry["children"], json!([]));
    assert_eq!(entry["prefab"], "prefabs/lamp.pfb");
}

#[test]
fn the_list_shows_the_world_transform_of_this_moment() {
    let mut game = Game::new();
    let root = game.add_3d("root", None, turned_and_doubled());
    let child = game.add_3d("child", Some(root), Transform3D::from_xyz(1.0, 0.0, 0.0));
    let world = game.entry(child)["world_transform3d"].clone();
    assert_near(&world["position"], &[10.0, 2.0, 0.0]);
    assert_near(&world["scale"], &[2.0, 2.0, 2.0]);

    let update = json!({ "id": root.to_u64(), "x": 0.0 });
    game.rpc
        .dispatch(&mut game.app, "scene.update", update)
        .unwrap();

    let world = game.entry(child)["world_transform3d"].clone();
    assert_near(&world["position"], &[0.0, 2.0, 0.0]);
    assert!(game.entry(child).get("world_transform2d").is_none());
}

#[test]
fn the_list_shows_the_2d_world_transform_also_at_a_scale_of_zero() {
    let mut game = Game::new();
    let root = game.add("root", None);
    let child = game.add("child", Some(root));
    let world = &mut game.app.world;
    world.insert_component(root, Transform2D::from_xy(3.0, 4.0).with_scale(0.0, 0.0));
    world.insert_component(child, Transform2D::from_xy(1.0, 0.0).with_z(2.0));

    let world = game.entry(child)["world_transform2d"].clone();

    assert_near(&world["position"], &[3.0, 4.0]);
    assert_near(&world["scale"], &[0.0, 0.0]);
    assert_eq!(world["z"], 2.0);
}

#[test]
fn set_parent_keeps_the_world_transform_or_the_local_transform() {
    let mut game = Game::new();
    let root = game.add_3d("root", None, turned_and_doubled());
    let child = game.add_3d("child", None, Transform3D::from_xyz(10.0, 2.0, 0.0));
    let [root_id, id] = [root, child].map(Entity::to_u64);

    let answer = call(
        &mut game,
        "scene.set_parent",
        json!({ "id": id, "parent": root_id }),
    );
    assert_eq!(answer.unwrap()["id"], id);
    let entry = game.entry(child);
    assert_eq!(entry["parent"], root_id);
    assert_near(&entry["transform3d"]["position"], &[1.0, 0.0, 0.0]);
    assert_near(&entry["world_transform3d"]["position"], &[10.0, 2.0, 0.0]);

    let local = json!({ "id": id, "parent": null, "keep_world": false });
    call(&mut game, "scene.set_parent", local).unwrap();
    let entry = game.entry(child);
    assert_eq!(entry["parent"], Value::Null);
    assert_near(&entry["world_transform3d"]["position"], &[1.0, 0.0, 0.0]);
}

#[test]
fn set_parent_refuses_a_cycle_and_an_entity_that_is_gone() {
    let mut game = Game::new();
    let root = game.add("root", None);
    let child = game.add("child", Some(root));
    let gone = game.add("gone", None);
    game.app.world.despawn(gone);
    let [root, child, gone] = [root, child, gone].map(Entity::to_u64);
    let before = call(&mut game, "scene.tree", json!({})).unwrap();

    for (id, parent, expected) in [
        (
            root,
            child,
            format!("entity {child} is in the tree of entity {root}, so it cannot be its parent"),
        ),
        (
            root,
            root,
            format!("entity {root} is in the tree of entity {root}, so it cannot be its parent"),
        ),
        (
            gone,
            root,
            format!("entity {gone} does not exist or was despawned"),
        ),
        (
            child,
            gone,
            format!("the parent {gone} does not exist or was despawned"),
        ),
    ] {
        let params = json!({ "id": id, "parent": parent });
        let error = call(&mut game, "scene.set_parent", params).unwrap_err();
        assert_eq!(error, (-32000, expected));
    }
    assert_eq!(call(&mut game, "scene.tree", json!({})).unwrap(), before);

    // A call with no parent is not a call that makes a root.
    let error = call(&mut game, "scene.set_parent", json!({ "id": child })).unwrap_err();
    assert_eq!(error.0, -32602);
}

#[test]
fn a_world_position_gives_the_local_transform_under_the_parent() {
    let mut game = Game::new();
    let root = game.add_3d("root", None, turned_and_doubled());
    let child = game.add_3d("child", Some(root), Transform3D::from_xyz(5.0, 5.0, 5.0));
    let [root_id, id] = [root, child].map(Entity::to_u64);
    let method = "scene.set_world_position";

    let params = json!({ "id": id, "position": [10.0, 2.0, 0.0] });
    assert_eq!(call(&mut game, method, params).unwrap()["id"], id);
    let entry = game.entry(child);
    assert_near(&entry["transform3d"]["position"], &[1.0, 0.0, 0.0]);
    assert_near(&entry["world_transform3d"]["position"], &[10.0, 2.0, 0.0]);

    let flat = game.add("flat", None);
    let world = &mut game.app.world;
    world.insert_component(flat, Transform2D::from_xy(1.0, 1.0));
    let params = json!({ "id": flat.to_u64(), "position": [3.0, 4.0] });
    call(&mut game, method, params).unwrap();
    assert_near(&game.entry(flat)["transform2d"]["position"], &[3.0, 4.0]);

    let params = json!({ "id": root_id, "position": [3.0, 4.0] });
    let error = call(&mut game, method, params).unwrap_err();
    assert_eq!(
        error,
        (-32000, format!("entity {root_id} has no 2D transform"))
    );
    let params = json!({ "id": id, "position": [3.0] });
    assert_eq!(call(&mut game, method, params).unwrap_err().0, -32602);
}

/// A dynamic 2D body and a dynamic 3D body at the origin, after a fixed step.
fn add_bodies(game: &mut Game) -> [Entity; 2] {
    let [flat, solid] = ["flat", "solid"].map(|name| game.add(name, None));
    let world = &mut game.app.world;
    for body in [flat, solid] {
        let kind = BodyKind::Dynamic;
        world.insert_component(
            body,
            Body {
                kind,
                ..Body::default()
            },
        );
    }
    world.insert_component(flat, Transform2D::default());
    world.insert_component(flat, InterpolatedPose2D::new(Transform2D::default()));
    world.insert_component(solid, Transform3D::default());
    world.insert_component(solid, InterpolatedPose3D::new(Transform3D::default()));
    world.insert_resource(PhysicsInterpolationEnabled(true));
    [flat, solid]
}

/// If physics takes the last move of each body as a teleport.
fn teleports(game: &Game, [flat, solid]: [Entity; 2]) -> [bool; 2] {
    let world = &game.app.world;
    [
        world.get_component::<PhysicsTeleport2D>(flat).is_some(),
        world.get_component::<PhysicsTeleport3D>(solid).is_some(),
    ]
}

/// The picture blends the last two fixed poses of a body, so an old pose would stay in the picture.
#[test]
fn a_world_position_of_a_body_is_a_teleport_and_in_the_picture_at_once() {
    let mut game = Game::new();
    let bodies @ [flat, solid] = add_bodies(&mut game);

    for (body, position) in [(flat, json!([0, 7])), (solid, json!([0, 7, 0]))] {
        let params = json!({ "id": body.to_u64(), "position": position });
        call(&mut game, "scene.set_world_position", params).unwrap();
    }

    assert_eq!(teleports(&game, bodies), [true, true]);
    let world = &game.app.world;
    let shown = render_world_transform_2d(world, flat).unwrap();
    assert_eq!(shown.affine.translation.y, 7.0);
    let shown = render_world_transform_3d(world, solid).unwrap();
    assert_eq!(shown.0.translation.y, 7.0);
}

#[test]
fn set_parent_teleports_a_body_only_if_its_world_transform_changes() {
    for keep_world in [true, false] {
        let mut game = Game::new();
        let bodies = add_bodies(&mut game);
        let parent = game.add_3d("parent", None, turned_and_doubled());
        let world = &mut game.app.world;
        world.insert_component(parent, Transform2D::from_xy(5.0, 0.0));
        for body in bodies {
            let params =
                json!({ "id": body.to_u64(), "parent": parent.to_u64(), "keep_world": keep_world });
            call(&mut game, "scene.set_parent", params).unwrap();
        }
        assert_eq!(teleports(&game, bodies), [!keep_world; 2]);
    }
}

#[test]
fn a_spawn_can_put_the_entity_under_a_parent() {
    let mut game = Game::new();
    let root = game.add_3d("root", None, turned_and_doubled()).to_u64();
    for (method, position) in [
        ("scene.spawn", json!({ "x": 1.0, "parent": root })),
        (
            "scene.spawn3d",
            json!({ "position": [1.0, 0.0, 0.0], "parent": root }),
        ),
    ] {
        let id = call(&mut game, method, position).unwrap()["id"].clone();
        let child = game.entry(Entity::from_u64(id.as_u64().unwrap()));
        assert_eq!(child["parent"], root, "{method}");
    }
    let answer = call(&mut game, "scene.tree", json!({})).unwrap();
    assert_eq!(answer["roots"], json!([root]));
    let mesh = &answer["entities"][2];
    assert_near(&mesh["transform3d"]["position"], &[1.0, 0.0, 0.0]);
    assert_near(&mesh["world_transform3d"]["position"], &[10.0, 2.0, 0.0]);
}

#[test]
fn a_spawn_under_a_parent_that_is_gone_makes_no_entity() {
    let mut game = Game::new();
    let gone = game.add("gone", None);
    game.app.world.despawn(gone);
    let gone = gone.to_u64();
    for method in ["scene.spawn", "scene.spawn3d"] {
        let error = call(&mut game, method, json!({ "parent": gone })).unwrap_err();
        let expected = format!("the parent {gone} does not exist or was despawned");
        assert_eq!(error, (-32000, expected), "{method}");
    }
    assert_eq!(game.app.world.entity_count(), 0);
}
