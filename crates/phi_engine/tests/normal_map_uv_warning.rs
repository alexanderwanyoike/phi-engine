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

#[test]
fn a_normal_map_on_a_primitive_with_no_uv0_gives_one_warning() {
    let (mut root, bin) = material_maps::textured_quad();
    root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap()
        .remove("TEXCOORD_0");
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

    let log = log_lines::log_lines(|| {
        for _ in 0..3 {
            app.tick(1.0 / 60.0);
        }
    })
    .join("\n");
    assert_eq!(
        log.matches(&format!(
            "{FILE}#Mesh0/Primitive0 has a normal map but no UV0, so it has no tangents. Add UV coordinates to the model."
        ))
        .count(),
        1,
        "{log}"
    );
}
