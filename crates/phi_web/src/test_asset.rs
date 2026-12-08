use phi_engine::asset::{
    AssetError, AssetLoader, AssetPath, AssetServer, DependencyBytes, LoadContext, MemoryReader,
};

struct TestLoader;

impl AssetLoader for TestLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["png"]
    }

    fn dependencies(&self, _: &[u8], _: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        Ok(vec![
            AssetPath::new("assets/images/test.bin").expect("test dependency path")
        ])
    }

    fn load(
        &self,
        _: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        context.set_asset(());
        Ok(())
    }
}

pub(crate) fn held_test_asset() -> AssetServer {
    let reader = MemoryReader::default();
    let path = AssetPath::new("assets/images/test.png").expect("test asset path");
    reader
        .insert(&path.to_string(), vec![1])
        .expect("test asset");
    reader
        .insert("assets/images/test.bin", vec![2])
        .expect("test dependency");
    let mut server = AssetServer::new(reader);
    server.add_loader(TestLoader);
    server.hold([path]);
    server
}
