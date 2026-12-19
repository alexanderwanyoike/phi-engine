//! Tests that `scene.update` changes the material of a live mesh.

use std::path::Path;

use phi_asset::{AssetPath, AssetServer, LoadState, MemoryReader};
use phi_core::{App, Entity, Transform3D};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{
    Mesh3D, RenderTextureSize, RenderTextures, ScenePlugin, TextureLink, TextureMapping,
};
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

#[test]
fn a_bad_scale_or_strength_gives_the_range_error_and_changes_nothing() {
    let (mut app, mut rpc) = game(images());
    let id = spawn_cube(&mut app, &mut rpc);
    let entity = Entity::from_u64(id);
    let before = mesh(&app, id).material;
    let position = app
        .world
        .get_component::<Transform3D>(entity)
        .unwrap()
        .position;

    for (material, expected) in [
        (
            json!({ "unlit": true, "occlusion_strength": 1.5 }),
            "scene.update material.occlusion_strength: needs a number from 0 to 1, such as 1. It is 1.5",
        ),
        (
            json!({ "unlit": true, "normal_scale": 1e40 }),
            "scene.update material.normal_scale: needs a finite number, such as 1. It is inf",
        ),
    ] {
        let error = rpc
            .dispatch(
                &mut app,
                "scene.update",
                json!({ "id": id, "x": 5, "material": material }),
            )
            .unwrap_err();

        assert_eq!(error, expected);
        assert_eq!(mesh(&app, id).material, before);
        assert_eq!(
            app.world.get_component::<Transform3D>(entity).unwrap().position,
            position
        );
    }
}

#[test]
fn a_material_patch_on_an_entity_with_no_mesh_gives_an_error() {
    let (mut app, mut rpc) = game(images());
    let id = app.world.spawn().to_u64();

    let error = update_material(&mut app, &mut rpc, id, json!({ "unlit": true })).unwrap_err();

    assert_eq!(
        error,
        format!("scene.update material: entity {id} has no Mesh3D")
    );
}

#[test]
fn an_agent_builds_a_live_portal_disk_from_a_render_texture() {
    let (mut app, mut rpc) = game(images());
    let textures =
        RenderTextures::new([("portal-view".to_owned(), RenderTextureSize::Scale(0.5))].into())
            .unwrap();
    let view = textures.get("portal-view").unwrap().0;
    app.insert_resource(textures);
    let id = spawn_cube(&mut app, &mut rpc);

    update_material(
        &mut app,
        &mut rpc,
        id,
        json!({
            "unlit": true,
            "texture_mapping": "screen",
            "base_color_texture": { "render_texture": "portal-view" }
        }),
    )
    .unwrap();

    let material = &mesh(&app, id).material;
    assert!(material.unlit);
    assert_eq!(material.texture_mapping, TextureMapping::Screen);
    assert_eq!(material.base_color_texture, Some(TextureLink::Render(view)));
    let scene = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();
    let exported = scene.to_string();
    assert!(
        exported.contains(r#""render_texture":"portal-view""#),
        "{exported}"
    );
}

#[test]
fn a_null_link_removes_the_map_and_a_missing_link_keeps_it() {
    let (mut app, mut rpc) = game(images());
    let id = spawn_cube(&mut app, &mut rpc);
    update_material(
        &mut app,
        &mut rpc,
        id,
        json!({ "normal_texture": BUMPS, "occlusion_texture": BUMPS }),
    )
    .unwrap();

    update_material(&mut app, &mut rpc, id, json!({ "normal_texture": null })).unwrap();

    let material = &mesh(&app, id).material;
    assert_eq!(material.normal_texture, None);
    assert!(material.occlusion_texture.is_some());
}

#[test]
fn the_entity_checks_come_before_the_image_wait() {
    let missing = "assets/images/missing.png";
    let (mut app, mut rpc) = game(images());
    let no_mesh = app.world.spawn().to_u64();
    let patch = json!({ "normal_texture": missing });

    let gone = update_material(&mut app, &mut rpc, 999, patch.clone()).unwrap_err();
    let plain = update_material(&mut app, &mut rpc, no_mesh, patch).unwrap_err();

    assert_eq!(gone, "entity 999 does not exist or was despawned");
    assert_eq!(
        plain,
        format!("scene.update material: entity {no_mesh} has no Mesh3D")
    );
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(server.state(&AssetPath::new(missing).unwrap()), None);
}

#[test]
fn a_null_value_or_an_unknown_key_gives_its_material_path_and_keeps_the_mesh() {
    let (mut app, mut rpc) = game(images());
    let id = spawn_cube(&mut app, &mut rpc);
    let before = mesh(&app, id).material;

    for (patch, expected) in [
        (
            json!({ "unlit": null }),
            "/material/unlit: null is not of type",
        ),
        (
            json!({ "normal_scale": null }),
            "/material/normal_scale: null is not of type",
        ),
        (
            json!({ "occlusion_strength": null }),
            "/material/occlusion_strength: null is not of type",
        ),
        (
            json!({ "texture_mapping": null }),
            "/material/texture_mapping: null is not of type",
        ),
        (
            json!({ "tint": [1, 0, 0, 1] }),
            "/material contains unlisted argument(s): tint",
        ),
    ] {
        let error = update_material(&mut app, &mut rpc, id, patch).unwrap_err();

        assert!(error.contains(expected), "{error}");
        assert_eq!(mesh(&app, id).material, before);
    }
}
