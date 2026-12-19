//! Tests that `scene.update` changes the material of a live mesh.

use std::path::Path;

use phi_asset::{AssetPath, AssetServer, LoadState, MemoryReader};
use phi_core::{App, Entity};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{Mesh3D, ScenePlugin, TextureLink};
use serde_json::{json, Value};

const BUMPS: &str = "assets/images/bumps.png";

fn png(pixel: [u8; 4]) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(1, 1, image::Rgba(pixel)))
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn images() -> MemoryReader {
    let reader = MemoryReader::default();
    reader.insert(BUMPS, png([128, 128, 255, 255])).unwrap();
    reader
}

fn game(reader: MemoryReader) -> (App, RpcDispatcher) {
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    (app, RpcDispatcher::new(64, 64, folder))
}

fn spawn_cube(app: &mut App, rpc: &mut RpcDispatcher) -> u64 {
    let spawned = rpc
        .dispatch(app, "scene.spawn3d", json!({ "shape": "cube" }))
        .unwrap();
    spawned["id"].as_u64().unwrap()
}

fn update_material(
    app: &mut App,
    rpc: &mut RpcDispatcher,
    id: u64,
    material: Value,
) -> Result<Value, String> {
    rpc.dispatch(
        app,
        "scene.update",
        json!({ "id": id, "material": material }),
    )
}

fn mesh(app: &App, id: u64) -> &Mesh3D {
    app.world
        .get_component::<Mesh3D>(Entity::from_u64(id))
        .unwrap()
}

#[test]
fn scene_update_sets_unlit_and_a_normal_map_on_a_live_mesh() {
    let (mut app, mut rpc) = game(images());
    let id = spawn_cube(&mut app, &mut rpc);

    update_material(
        &mut app,
        &mut rpc,
        id,
        json!({ "unlit": true, "normal_texture": BUMPS }),
    )
    .unwrap();

    let material = &mesh(&app, id).material;
    assert!(material.unlit);
    let normal = material
        .normal_texture
        .and_then(TextureLink::image_handle)
        .expect("the mesh has no normal map");
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(server.path(normal).unwrap().to_string(), BUMPS);
}

#[test]
fn scene_update_waits_until_a_new_image_loads() {
    let (mut app, mut rpc) = game(images());
    let id = spawn_cube(&mut app, &mut rpc);

    update_material(&mut app, &mut rpc, id, json!({ "normal_texture": BUMPS })).unwrap();

    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(
        server.state(&AssetPath::new(BUMPS).unwrap()),
        Some(&LoadState::Ready)
    );
}

#[test]
fn an_image_that_cannot_load_gives_the_load_error_and_keeps_the_mesh() {
    let missing = "assets/images/missing.png";
    let (mut app, mut rpc) = game(images());
    let id = spawn_cube(&mut app, &mut rpc);
    let before = mesh(&app, id).material;

    let error = update_material(
        &mut app,
        &mut rpc,
        id,
        json!({ "unlit": true, "normal_texture": missing }),
    )
    .unwrap_err();

    assert!(error.contains(missing), "{error}");
    assert_eq!(mesh(&app, id).material, before);
}
