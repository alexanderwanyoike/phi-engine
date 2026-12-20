// This test has its own binary. tracing keeps the interest of a log line for all threads.
// Another test that reaches the same warning on a thread with no subscriber can hide the warning from this test.

#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_render_wgpu/tests/support/log_lines.rs"]
mod log_lines;
#[path = "../../phi_scene/tests/gltf_fixture/material_maps.rs"]
mod material_maps;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::App;
use phi_render::RenderPlugin;
use phi_scene::{spawn_model, GltfLoader, Model, ModelInstanceNode};
use serde_json::json;

const FILE: &str = "assets/models/flat.glb";

/// The log of three frames of the quad with a normal map and no UV0, with or without `TANGENT`.
fn warnings(with_tangents: bool) -> String {
    let (mut root, mut bin) = material_maps::textured_quad();
    let attributes = root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap();
    attributes.remove("TEXCOORD_0");
    if with_tangents {
        attributes.insert("TANGENT".to_owned(), json!(4));
        let tangents = material_maps::view(
            &mut bin,
            [1.0_f32, 0.0, 0.0, 1.0]
                .repeat(4)
                .into_iter()
                .flat_map(f32::to_le_bytes),
        );
        let view = root["bufferViews"].as_array().unwrap().len();
        root["bufferViews"].as_array_mut().unwrap().push(tangents);
        root["accessors"]
            .as_array_mut()
            .unwrap()
            .push(json!({"bufferView": view, "componentType": 5126, "count": 4, "type": "VEC4"}));
        root["buffers"][0]["byteLength"] = json!(bin.len());
    }
    root["materials"][0]["normalTexture"] = json!({"index": 0});
    let reader = MemoryReader::default();
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server.load::<Model>(FILE).unwrap();
    server.poll();
    let mut app = App::new();
    app.add_plugin(RenderPlugin);
    app.world.insert_resource(server);
    let instance: ModelInstanceNode = serde_json::from_value(json!({"model": FILE})).unwrap();
    spawn_model(&mut app.world, &instance, None).unwrap();

    log_lines::log_lines(|| {
        for _ in 0..3 {
            app.tick(1.0 / 60.0);
        }
    })
    .join("\n")
}

const WARNING: &str =
    "has a normal map but no UV0, so it has no tangents. Add UV coordinates to the model.";

#[test]
fn a_normal_map_on_a_primitive_with_no_uv0_gives_one_warning() {
    let log = warnings(false);

    assert_eq!(
        log.matches(&format!("{FILE}#Mesh0/Primitive0 {WARNING}"))
            .count(),
        1,
        "{log}"
    );
}

#[test]
fn a_primitive_with_tangents_and_no_uv0_gives_no_warning() {
    let log = warnings(true);

    assert!(!log.contains(WARNING), "{log}");
}
