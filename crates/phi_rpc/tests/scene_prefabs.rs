use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::json;

#[test]
fn scene_load_rejects_a_missing_prefab_before_replacing_the_world() {
    let folder = std::env::temp_dir().join(format!("phi-prefab-load-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let scene = folder.join("new.scn");
    std::fs::write(
        &scene,
        r#"{"version":8,"entities":[{"prefab":"prefabs/missing.pfb"}]}"#,
    )
    .unwrap();
    let mut app = App::new();
    let old = app.world.spawn();
    let result = RpcDispatcher::new(64, 64, ProjectFolder::new(&folder)).dispatch(
        &mut app,
        "scene.load",
        json!({"path": "new.scn"}),
    );
    std::fs::remove_file(scene).unwrap();
    std::fs::remove_dir(folder).unwrap();

    let error = result.unwrap_err();
    assert!(
        error.contains("the project has no prefab file prefabs/missing.pfb"),
        "{error}"
    );
    assert_eq!(app.world.entities(), vec![old]);
}
