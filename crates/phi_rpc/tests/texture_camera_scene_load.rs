use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{MaterialFile, RenderTextureSize, RenderTextures};
use serde_json::json;

#[test]
fn a_bad_clip_plane_stops_scene_load_before_waiting_for_assets() {
    let folder =
        std::env::temp_dir().join(format!("phi-clip-plane-scene-load-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("new.scn"), json!({
        "version":19,
        "entities":[{
            "name":"PortalCamera",
            "texture_camera3d":{"target":"view","clip_plane":{"point":[0,0,0],"normal":[0,0,0]}},
            "mesh3d":{"mesh":"assets/absent.glb#Mesh0/Primitive0","material":MaterialFile::default(),"visible":true}
        }]
    }).to_string()).unwrap();
    let mut app = App::new();
    app.world.insert_resource(
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap(),
    );
    let old = app.world.spawn();
    let result = RpcDispatcher::new(64, 64, ProjectFolder::new(&folder)).dispatch(
        &mut app,
        "scene.load",
        json!({"path":"new.scn"}),
    );
    std::fs::remove_dir_all(&folder).unwrap();
    let error = result.unwrap_err();
    for word in ["new.scn", "PortalCamera", "clip_plane.normal", "nonzero"] {
        assert!(error.contains(word), "{word:?} missing from {error}");
    }
    assert_eq!(app.world.entities(), vec![old]);
}
