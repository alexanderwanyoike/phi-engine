//! Agents read and change the tree of entities.

use phi_core::{App, Entity, Name, Quat, Transform2D, Transform3D};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{set_parent, KeepTransform, PrefabInstance};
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
