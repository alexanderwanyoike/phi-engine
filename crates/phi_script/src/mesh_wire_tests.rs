use phi_asset::AssetServer;
use phi_core::Entity;
use phi_scene::{Material3D, MeshShape3D, MeshSource3D};
use serde_json::json;

use super::*;
use crate::wire_render_data::WireRenderData;

#[test]
fn a_script_mesh_becomes_a_set_mesh3d_command_of_the_bus() {
    let mesh: WireMesh3D = serde_json::from_value(json!({
        "shape": "sphere",
        "visible": true,
        "albedo": [0.5, 0.25, 1.0, 1.0],
        "metallic": 0.75,
        "roughness": 0.5,
        "emissive": [0.0, 0.0, 0.0, 1.0],
        "emissive_strength": 0.0,
        "normal_texture": "assets/images/bumps.png"
    }))
    .unwrap();

    let command = mesh.command(Entity::from_u64(7)).unwrap();

    let command = serde_json::to_value(command).unwrap();
    assert_eq!(command["type"], "set_mesh3d");
    assert_eq!(command["id"], 7);
    assert_eq!(command["mesh"]["shape"], "sphere");
    assert_eq!(command["mesh"]["material"]["metallic"], 0.75);
    assert_eq!(
        command["mesh"]["material"]["normal_texture"],
        "assets/images/bumps.png"
    );
}

#[test]
fn a_script_mesh_through_apply_keeps_the_game_material_of_the_entity() {
    let mut world = World::new();
    let mut server = AssetServer::default();
    let file = server.load("assets/materials/paint.mat").unwrap();
    world.insert_resource(server);
    let entity = world.spawn();
    let mut old = Mesh3D::new(MeshShape3D::Cube, Material3D::default());
    old.material.file = Some(file);
    world.insert_component(entity, old);
    let mesh: WireMesh3D = serde_json::from_value(json!({
        "shape": "sphere",
        "visible": true,
        "albedo": [0.5, 0.25, 1.0, 1.0],
        "metallic": 0.75,
        "roughness": 0.5,
        "emissive": [0.0, 0.0, 0.0, 1.0],
        "emissive_strength": 0.0
    }))
    .unwrap();

    WireRenderData {
        mesh3d: Some(mesh),
        ..Default::default()
    }
    .apply(&mut world, entity, None)
    .unwrap();

    let mesh = world.get_component::<Mesh3D>(entity).unwrap();
    assert_eq!(mesh.source, MeshSource3D::Shape(MeshShape3D::Sphere));
    assert_eq!(mesh.material.metallic, 0.75);
    assert_eq!(mesh.material.file, Some(file));
}
