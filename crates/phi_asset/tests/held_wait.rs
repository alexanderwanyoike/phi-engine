use std::time::Duration;

use phi_asset::{
    AssetError, AssetLoader, AssetPath, AssetServer, DependencyBytes, FileReader, LoadContext,
    ReadResult,
};

/// A disk that never gives the file.
struct StuckReader;

impl FileReader for StuckReader {
    fn start(&mut self, _: &AssetPath) {}

    fn poll(&mut self) -> Vec<ReadResult> {
        Vec::new()
    }
}

struct BytesLoader;

impl AssetLoader for BytesLoader {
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

#[test]
fn a_held_load_that_does_not_end_gives_an_error_with_the_time_limit() {
    let mut server = AssetServer::new(StuckReader);
    server.add_loader(BytesLoader);
    server.hold([AssetPath::new("assets/images/stuck.png").unwrap()]);

    let error = server.wait_held(Duration::from_millis(20)).unwrap_err();

    assert_eq!(error.to_string(), "the asset loads did not end in 20ms");
}
