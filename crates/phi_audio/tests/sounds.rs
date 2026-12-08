use std::time::Duration;

use phi_asset::{AssetError, AssetPath, AssetServer, LoadState, MemoryReader};
use phi_audio::AudioPlugin;
use phi_core::App;

const BAD_WAV: &str = "assets/sounds/broken.wav";

#[test]
fn a_bad_wav_fails_at_load_with_its_path() {
    let reader = MemoryReader::default();
    reader.insert(BAD_WAV, vec![1, 2, 3]).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AudioPlugin { headless: true });
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let path = AssetPath::new(BAD_WAV).unwrap();
    server.hold([path.clone()]);
    assert!(server
        .wait_ready(std::slice::from_ref(&path), Duration::from_secs(2))
        .is_err());
    assert!(
        matches!(
            server.state(&path),
            Some(LoadState::Failed(AssetError::Parse { path, .. })) if path == BAD_WAV
        ),
        "{:?}",
        server.state(&path)
    );
}
