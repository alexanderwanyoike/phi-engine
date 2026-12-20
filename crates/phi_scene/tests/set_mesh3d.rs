//! `SceneCommand::SetMesh3D` puts a whole mesh on an entity, so scripts and agents set meshes on
//! one bus.

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{Color, Entity, World};
use phi_scene::{
    apply_scene_command, Material3D, Mesh3D, MeshShape3D, MeshSource3D, SceneCommand, SceneError,
};
use serde_json::json;

const GAME_MATERIAL: &str = "assets/materials/paint.mat";

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(AssetServer::new(MemoryReader::default()));
    world
}

fn set_mesh(id: u64) -> SceneCommand {
    serde_json::from_value(json!({
        "type": "set_mesh3d",
        "id": id,
        "mesh": {
            "shape": "sphere",
            "visible": false,
            "material": {
                "albedo": { "r": 0.5, "g": 0.25, "b": 1.0, "a": 1.0 },
                "metallic": 0.75,
                "roughness": 0.5,
                "emissive": { "r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0 },
                "emissive_strength": 0.0,
                "base_color_texture": "assets/images/paint.png",
                "unlit": true
            }
        }
    }))
    .unwrap_or_else(|error| panic!("the command must read: {error}"))
}

#[test]
fn set_mesh3d_puts_the_mesh_on_the_entity_and_keeps_its_game_material() {
    let mut world = world();
    let file = world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .load(GAME_MATERIAL)
        .unwrap();
    let entity = world.spawn();
    let mut old = Mesh3D::new(MeshShape3D::Cube, Material3D::default());
    old.material.file = Some(file);
    world.insert_component(entity, old);

    apply_scene_command(&mut world, set_mesh(entity.to_u64())).unwrap();

    let mesh = world.get_component::<Mesh3D>(entity).unwrap();
    assert_eq!(mesh.source, MeshSource3D::Shape(MeshShape3D::Sphere));
    assert!(!mesh.visible);
    assert_eq!(mesh.material.albedo, Color::rgba(0.5, 0.25, 1.0, 1.0));
    assert_eq!(mesh.material.metallic, 0.75);
    assert!(mesh.material.unlit);
    let server = world.get_resource::<AssetServer>().unwrap();
    let image = mesh.material.base_color_texture.unwrap().image_handle();
    assert_eq!(
        server.path(image.unwrap()).unwrap().to_string(),
        "assets/images/paint.png"
    );
    assert_eq!(mesh.material.file, Some(file));
}

#[test]
fn set_mesh3d_refuses_an_entity_that_is_not_alive() {
    let mut world = world();
    let id = Entity::from_u64(41).to_u64();

    let error = apply_scene_command(&mut world, set_mesh(id)).unwrap_err();

    assert!(matches!(error, SceneError::EntityNotFound(41)), "{error}");
}
