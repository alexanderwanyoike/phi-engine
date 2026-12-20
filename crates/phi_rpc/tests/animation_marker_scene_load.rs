#[path = "../../phi_scene/tests/gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod tracks;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::GltfLoader;
use serde_json::json;

const MODEL: &str = "assets/models/walker.glb";

fn walker() -> Vec<u8> {
    let (mut root, mut bytes) = clip_only::clip_only();
    let clip = tracks::add_animation(&mut root, Some("Walk"));
    tracks::add_track(
        &mut root,
        &mut bytes,
        clip,
        tracks::Track {
            node: 0,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
        },
    );
    glb::glb(root, bytes)
}

#[test]
fn a_bad_marker_stops_scene_load_with_the_scene_file_and_the_json_path() {
    let folder = std::env::temp_dir().join(format!("phi-marker-scene-load-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let scene = json!({
        "version": 23,
        "entities": [{ "model": MODEL, "animator": { "markers": { "Walk": { "step": 1.5 } } } }]
    });
    std::fs::write(folder.join("arena.scn"), scene.to_string()).unwrap();
    let reader = MemoryReader::default();
    reader.insert(MODEL, walker()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let mut app = App::new();
    app.insert_resource(server);
    let old = app.world.spawn();
    let result = RpcDispatcher::new(64, 64, ProjectFolder::new(&folder)).dispatch(
        &mut app,
        "scene.load",
        json!({ "path": "arena.scn" }),
    );
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(
        result.unwrap_err(),
        "cannot load scene arena.scn: entities[0].animator.markers.Walk.step: needs a time from 0 \
         to 1 seconds, such as 0.5. It is 1.5."
    );
    assert_eq!(app.world.entities(), vec![old]);
}
