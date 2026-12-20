//! `SceneCommand::SetComponents` puts whole components on an entity from their file forms, so
//! the scripts write entity data through the command bus.

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{Color, Entity, Name, Tag, Transform2D, Transform3D, Vec2, World};
use phi_scene::{
    apply_scene_command, Mesh3D, MeshShape3D, MeshSource3D, PointLight, RenderTextureSize,
    RenderTextures, SceneCommand, SceneError, SpotLight, Sprite2D, TextureCamera2D,
    TextureCamera3D, ViewLayer, ViewLayerNames,
};
use serde_json::{json, Value};

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(AssetServer::new(MemoryReader::default()));
    world.insert_resource(ViewLayerNames::new(vec!["portal".to_owned()]).unwrap());
    let size = RenderTextureSize::Pixels(4, 4);
    world.insert_resource(RenderTextures::new([("view".to_owned(), size)].into()).unwrap());
    world
}

fn set(world: &mut World, entity: Entity, components: Value) -> Result<(), SceneError> {
    let command: SceneCommand = serde_json::from_value(json!({
        "type": "set_components",
        "id": entity.to_u64(),
        "components": components
    }))
    .unwrap_or_else(|error| panic!("the command must read: {error}"));
    apply_scene_command(world, command).map(|_| ())
}

fn color() -> Value {
    json!({ "r": 1.0, "g": 0.5, "b": 0.25, "a": 1.0 })
}

#[test]
fn set_components_puts_each_component_on_the_entity() {
    let mut world = world();
    let entity = world.spawn();

    set(
        &mut world,
        entity,
        json!([
            { "name": "Lamp" },
            { "tag": "light" },
            { "transform2d": { "position": [1.0, 2.0], "rotation": 0.5, "scale": [2.0, 3.0], "z": 4.0 } },
            { "transform3d": { "position": [1.0, 2.0, 3.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0] } },
            { "sprite2d": { "color": color(), "emissive": 2.0, "shape": "circle", "visible": true } },
            { "mesh3d": { "shape": "sphere", "visible": true, "material": {
                "albedo": color(), "metallic": 0.0, "roughness": 1.0,
                "emissive": color(), "emissive_strength": 0.0
            } } },
            { "point_light": { "color": color(), "intensity": 3.0, "radius": 4.0 } },
            { "spot_light": { "color": color(), "intensity": 5.0, "range": 6.0, "inner_angle": 0.25, "outer_angle": 0.5 } },
            { "view_layer": "portal" },
            { "texture_camera2d": { "target": "view" } },
            { "texture_camera3d": { "target": "view", "layers": ["portal"] } }
        ]),
    )
    .unwrap();

    assert_eq!(world.get_component::<Name>(entity).unwrap().0, "Lamp");
    assert_eq!(world.get_component::<Tag>(entity).unwrap().0, "light");
    let flat = world.get_component::<Transform2D>(entity).unwrap();
    assert_eq!((flat.position, flat.z), (Vec2::new(1.0, 2.0), 4.0));
    let transform = world.get_component::<Transform3D>(entity).unwrap();
    assert_eq!(transform.position.to_array(), [1.0, 2.0, 3.0]);
    let sprite = world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!(
        (sprite.color, sprite.emissive),
        (Color::rgba(1.0, 0.5, 0.25, 1.0), 2.0)
    );
    let mesh = world.get_component::<Mesh3D>(entity).unwrap();
    assert_eq!(mesh.source, MeshSource3D::Shape(MeshShape3D::Sphere));
    assert_eq!(
        world.get_component::<PointLight>(entity).unwrap().radius,
        4.0
    );
    assert_eq!(world.get_component::<SpotLight>(entity).unwrap().range, 6.0);
    let layer = phi_scene::view_layer_names(&world).layer("portal").unwrap();
    assert_eq!(*world.get_component::<ViewLayer>(entity).unwrap(), layer);
    assert!(world.get_component::<TextureCamera2D>(entity).is_some());
    assert!(world.get_component::<TextureCamera3D>(entity).is_some());
}

#[test]
fn set_components_refuses_an_entity_that_is_not_alive() {
    let mut world = world();

    let error = set(
        &mut world,
        Entity::from_u64(41),
        json!([{ "tag": "light" }]),
    )
    .unwrap_err();

    assert!(matches!(error, SceneError::EntityNotFound(41)), "{error}");
}

#[test]
fn a_refused_component_leaves_every_component_of_the_command_unchanged() {
    let mut world = world();
    let entity = world.spawn();

    let error = set(
        &mut world,
        entity,
        json!([
            { "tag": "light" },
            { "sprite2d": { "color": color(), "emissive": 1.0, "shape": "quad", "visible": true } },
            { "view_layer": "ghost" }
        ]),
    )
    .unwrap_err();

    assert!(error.to_string().contains("ghost"), "{error}");
    assert!(world.get_component::<Tag>(entity).is_none());
    assert!(world.get_component::<Sprite2D>(entity).is_none());
    assert!(world.get_component::<ViewLayer>(entity).is_none());
}
