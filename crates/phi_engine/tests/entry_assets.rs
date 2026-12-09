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
