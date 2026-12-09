use std::path::Path;

use phi_asset::{
    AssetError, AssetLoader, AssetPath, AssetServer, DependencyBytes, LoadContext, MemoryReader,
};
use phi_core::{Name, Time};
use phi_engine::LoadedProject;

struct TestLoader;

impl AssetLoader for TestLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["png"]
    }

    fn dependencies(&self, _: &[u8], _: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        Ok(vec![AssetPath::new("assets/images/fixture.bin").unwrap()])
    }

    fn load(
        &self,
        _: &[u8],
        dependencies: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        context.set_asset(dependencies.values().next().unwrap().clone());
        Ok(())
    }
}

#[test]
fn desktop_start_waits_for_held_assets_without_a_game_step() {
    let project = LoadedProject::load(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change"),
    )
    .unwrap();
    let reader = MemoryReader::default();
    let path = AssetPath::new("assets/images/fixture.png").unwrap();
    reader.insert(&path.to_string(), vec![1]).unwrap();
    reader
        .insert("assets/images/fixture.bin", vec![42])
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(TestLoader);
    let handle = server.load::<Vec<u8>>(&path.to_string()).unwrap();
    server.hold([path]);

    let app = project.build_app_with_assets(true, server).unwrap();
    let store = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(
        store.assets::<Vec<u8>>().get(handle).unwrap().as_slice(),
        &[42]
    );
    assert!(!store.is_holding());
    assert_eq!(
        app.world
            .get_resource::<Time>()
            .map_or(0, |time| time.frame),
        0
    );
    assert!(app
        .world
        .query::<Name>()
        .iter()
        .any(|(_, name)| name.0 == "Switch"));
}

const MODEL: &str = "assets/models/start.gltf";

fn project_with_a_model_prefab() -> LoadedProject {
    use phi_script::ScriptSource;
    use std::collections::BTreeMap;
    let manifest = r#"
[project]
name = "Model start"
entry_scene = "scenes/main.scn"
scripts_entry = "scripts/index.ts"
"#;
    let scene = serde_json::json!({
        "version": 16,
        "entities": [{"prefab": "prefabs/start.pfb"}]
    });
    let prefab = serde_json::json!({
        "version": 16,
        "root": {"name": "Holder", "children": [{"model": MODEL, "name": "Placed"}]}
    });
    LoadedProject::from_sources(
        manifest,
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::from([("prefabs/start.pfb".to_owned(), prefab.to_string())]),
        BTreeMap::new(),
        ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/scene_change/scripts/index.ts"),
        ),
    )
    .unwrap()
}

#[test]
fn the_desktop_holds_the_entry_prefab_model_without_a_prior_request() {
    use phi_asset::LoadState;
    use phi_scene::ModelInstance;

    let project = project_with_a_model_prefab();
    let reader = MemoryReader::default();
    reader.insert(MODEL, br#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"name":"Loaded"}]}"#.to_vec()).unwrap();
    let app = project
        .build_app_with_assets(true, AssetServer::new(reader))
        .unwrap();
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(
        server.state(&AssetPath::new(MODEL).unwrap()),
        Some(&LoadState::Ready)
    );
    assert!(!server.is_holding());
    assert_eq!(
        app.world
            .get_resource::<Time>()
            .map_or(0, |time| time.frame),
        0
    );
    assert_eq!(app.world.query::<ModelInstance>().len(), 1);
    assert!(app
        .world
        .query::<Name>()
        .iter()
        .any(|(_, name)| name.0 == "Loaded"));
}

#[test]
fn the_desktop_reports_a_missing_model_during_the_held_start() {
    let error = project_with_a_model_prefab()
        .build_app_with_assets(true, AssetServer::new(MemoryReader::default()))
        .err()
        .expect("a missing model stops startup");
    assert!(error.to_string().contains(MODEL), "{error}");
}
