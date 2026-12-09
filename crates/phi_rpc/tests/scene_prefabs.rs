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

#[test]
fn scene_load_waits_for_held_assets_without_stepping_the_game() {
    use phi_asset::{
        AssetError, AssetLoader, AssetPath, AssetServer, DependencyBytes, LoadContext, LoadState,
        MemoryReader,
    };
    use phi_core::Time;

    struct TestLoader;
    impl AssetLoader for TestLoader {
        fn extensions(&self) -> &'static [&'static str] {
            &["png"]
        }

        fn load(
            &self,
            bytes: &[u8],
            _: &DependencyBytes,
            context: &mut LoadContext,
        ) -> Result<(), AssetError> {
            context.set_asset(bytes.to_vec());
            Ok(())
        }
    }

    let folder = std::env::temp_dir().join(format!("phi-held-scene-load-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("new.scn"), r#"{"entities":[{"name":"New"}]}"#).unwrap();
    let reader = MemoryReader::default();
    let path = AssetPath::new("assets/images/test.png").unwrap();
    reader.insert(&path.to_string(), vec![42]).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(TestLoader);
    server.hold([path.clone()]);

    let mut app = App::new();
    app.insert_resource(server);
    let result = RpcDispatcher::new(64, 64, ProjectFolder::new(&folder)).dispatch(
        &mut app,
        "scene.load",
        json!({"path": "new.scn"}),
    );
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(result.unwrap()["loaded_entities"], 1);
    assert_eq!(
        app.world
            .get_resource::<AssetServer>()
            .unwrap()
            .state(&path),
        Some(&LoadState::Ready)
    );
    assert_eq!(
        app.world
            .get_resource::<Time>()
            .map_or(0, |time| time.frame),
        0
    );
}
